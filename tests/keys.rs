use app::actions::invoices::{self, NewItem};
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn records_are_reached_by_their_key_not_their_id(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let invoice = invoices::create(client.id as i64, vec![NewItem::manual("Hosting", 1000)], None, None).await?;

    app.get(format!("/client/invoices/{}", invoice.uuid))
        .acting_as(&client)
        .await
        .assert_ok();
    app.get(format!("/admin/invoices/{}", invoice.uuid))
        .acting_as(&admin)
        .await
        .assert_ok();
    app.get(format!("/admin/clients/{}", client.uuid))
        .acting_as(&admin)
        .await
        .assert_ok();

    app.get(format!("/client/invoices/{}", invoice.id))
        .acting_as(&client)
        .await
        .assert_not_found();
    app.get(format!("/admin/clients/{}", client.id))
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_key_only_opens_the_clients_own_records(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let someone_else = User::factory().create().await?;
    let invoice = invoices::create(owner.id as i64, vec![NewItem::manual("Hosting", 1000)], None, None).await?;

    app.get(format!("/client/invoices/{}", invoice.uuid))
        .acting_as(&someone_else)
        .await
        .assert_not_found();

    Ok(())
}

async fn latest_key(table: &str) -> laravel::Result<String> {
    let key: Option<laravel::str::Uuid> = match table {
        "quotes" => {
            laravel::db::query!("SELECT uuid FROM quotes ORDER BY id DESC LIMIT 1")
                .scalar()
                .await?
        }
        _ => {
            laravel::db::query!("SELECT uuid FROM domains ORDER BY id DESC LIMIT 1")
                .scalar()
                .await?
        }
    };

    Ok(key.expect("a row").to_string())
}

#[laravel::test]
async fn quotes_and_domains_open_by_their_keys(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    app.post("/admin/quotes")
        .acting_as(&admin)
        .json(json!({
            "user_id": client.id, "subject": "New site", "valid_until": "2030-01-01",
            "items": [{ "description": "Design", "quantity": 1, "unit_amount": 5000 }],
        }))
        .await
        .assert_redirect();
    let quote = latest_key("quotes").await?;
    app.post(format!("/admin/quotes/{quote}/delivery"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.get(format!("/client/quotes/{quote}"))
        .acting_as(&client)
        .await
        .assert_ok();
    app.post(format!("/client/quotes/{quote}/response"))
        .acting_as(&client)
        .json(json!({ "decision": "accept" }))
        .await
        .assert_redirect();
    let page = app.get(format!("/admin/quotes/{quote}")).acting_as(&admin).await;
    let invoice: Option<laravel::str::Uuid> =
        laravel::db::query!("SELECT i.uuid FROM invoices i JOIN quotes q ON q.invoice_id = i.id")
            .scalar()
            .await?;
    page.assert_inertia()
        .equals("quote.uuid", json!(quote))
        .equals("quote.invoice_uuid", json!(invoice.expect("an invoice").to_string()));

    app.post("/admin/domains")
        .acting_as(&admin)
        .json(json!({
            "user_id": client.id, "name": "example.com", "kind": "existing", "registrar": "manual",
            "status": "active", "billing_cycle": "annually", "recurring_amount": 1500, "auto_renew": true,
            "nameservers": [],
        }))
        .await
        .assert_redirect();
    let domain = latest_key("domains").await?;
    app.get(format!("/admin/domains/{domain}"))
        .acting_as(&admin)
        .await
        .assert_ok();
    app.get(format!("/client/domains/{domain}"))
        .acting_as(&client)
        .await
        .assert_ok();
    app.get("/admin/domains").acting_as(&admin).await.assert_ok();
    app.get("/admin/quotes").acting_as(&admin).await.assert_ok();
    app.get("/client/quotes").acting_as(&client).await.assert_ok();

    Ok(())
}
