use app::seeders;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_demo_fills_every_part_of_the_app(app: Application) -> laravel::Result<()> {
    app.seed(seeders::demo).await;

    let clients: Option<i64> = db::query!("SELECT COUNT(*) FROM users WHERE role = 'client'")
        .scalar()
        .await?;
    let paid: Option<i64> = db::query!("SELECT COUNT(*) FROM payments").scalar().await?;
    let tickets: Option<i64> = db::query!("SELECT COUNT(*) FROM tickets").scalar().await?;
    let articles: Option<i64> = db::query!("SELECT COUNT(*) FROM help_articles").scalar().await?;
    assert!(clients.unwrap_or_default() >= 30);
    assert!(paid.unwrap_or_default() >= 50);
    assert!(tickets.unwrap_or_default() >= 5);
    assert!(articles.unwrap_or_default() >= 5);
    let unpaid: Option<i64> = db::query!("SELECT COUNT(*) FROM invoices WHERE status = 'unpaid'")
        .scalar()
        .await?;
    assert!(unpaid.unwrap_or_default() > 0, "some invoices are still to be paid");

    app.post("/admin/login")
        .json(json!({ "email": "admin@cloudonex.com", "password": "demo1234" }))
        .await
        .assert_redirect_to("/admin");
    app.post("/login")
        .json(json!({ "email": "client@example.com", "password": "demo1234" }))
        .await
        .assert_redirect_to("/client");

    Ok(())
}

#[laravel::test]
async fn redirects_keep_https_behind_the_local_proxy(app: Application) -> laravel::Result<()> {
    app.seed(seeders::demo).await;

    let response = app
        .post("/login")
        .header("X-Forwarded-Proto", "https")
        .header("X-Forwarded-Host", "demo.example.com")
        .json(json!({ "email": "client@example.com", "password": "demo1234" }))
        .await;
    let location = response.header("location").unwrap_or_default().to_owned();
    assert!(
        location.starts_with("https://demo.example.com/"),
        "redirected to {location}"
    );

    Ok(())
}

#[laravel::test]
async fn the_demo_affiliate_pages_open(app: Application) -> laravel::Result<()> {
    app.seed(seeders::demo).await;
    let admin = app::models::User::query()
        .filter(app::models::User::email.eq("admin@cloudonex.com"))
        .first()
        .await?
        .expect("admin");
    let client = app::models::User::query()
        .filter(app::models::User::email.eq("client@example.com"))
        .first()
        .await?
        .expect("client");

    app.get("/admin/affiliates").acting_as(&admin).await.assert_ok();
    app.get("/client/affiliate").acting_as(&client).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn new_installs_and_the_demo_use_the_neutral_theme(app: Application) -> laravel::Result<()> {
    assert_eq!(app::support::branding::get().await?.primary_color, "#0f172a");

    app.seed(seeders::demo).await;
    assert_eq!(app::support::branding::get().await?.primary_color, "#0f172a");

    Ok(())
}
