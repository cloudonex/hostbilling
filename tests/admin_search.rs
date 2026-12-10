use app::actions::invoices::{self, NewItem};
use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

async fn client(name: &str, email: &str) -> laravel::Result<User> {
    let client = User::factory().create().await?;
    db::query!("UPDATE users SET name = {name}, email = {email}, company = 'Acme Studio' WHERE id = {client.id}")
        .update()
        .await?;

    Ok(User::find(client.id).await?.expect("client"))
}

#[laravel::test]
async fn staff_find_clients_and_their_records_from_one_box(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let ada = client("Ada Lovelace", "ada@example.org").await?;
    client("Grace Hopper", "grace@example.org").await?;
    let invoice = invoices::create(ada.id as i64, vec![NewItem::manual("Hosting", 1500)], None, None).await?;

    let response = app.get("/admin/search?q=lovelace").acting_as(&admin).await;
    response
        .assert_ok()
        .assert_json_path("0.kind", "clients")
        .assert_json_count_at("0.results", 1)
        .assert_json_path("0.results.0.title", "Ada Lovelace")
        .assert_json_path("0.results.0.subtitle", "ada@example.org · Acme Studio")
        // Her invoice is found through her name too.
        .assert_json_path("1.kind", "invoices")
        .assert_json_path("1.results.0.total", invoice.total);
    let url = response.json()[0]["results"][0]["url"].as_str().map(str::to_owned);
    assert_eq!(url, Some(format!("/admin/clients/{}", ada.uuid)));

    app.get(format!("/admin/search?q={}", invoice.number))
        .acting_as(&admin)
        .await
        .assert_json_path("0.kind", "invoices")
        .assert_json_path("0.results.0.title", &invoice.number);

    // One letter is too little to search, and wildcards are taken literally.
    app.get("/admin/search?q=a")
        .acting_as(&admin)
        .await
        .assert_json_count(0);
    app.get("/admin/search?q=%25%25")
        .acting_as(&admin)
        .await
        .assert_json_count(0);

    Ok(())
}

#[laravel::test]
async fn results_follow_the_searchers_permissions(app: Application) -> laravel::Result<()> {
    let ada = client("Ada Lovelace", "ada@example.org").await?;
    invoices::create(ada.id as i64, vec![NewItem::manual("Hosting", 1500)], None, None).await?;
    let role: Option<i64> = db::query!(
        "INSERT INTO roles (name, permissions) VALUES ('Invoice readers', '[\"invoices.view\"]') RETURNING id"
    )
    .scalar()
    .await?;
    let billing = User::factory().staff(role.expect("role")).create().await?;

    app.get("/admin/search?q=lovelace")
        .acting_as(&billing)
        .await
        .assert_json_count(1)
        .assert_json_path("0.kind", "invoices");
    app.get("/admin/search?q=lovelace")
        .acting_as(&ada)
        .await
        .assert_not_found();

    Ok(())
}
