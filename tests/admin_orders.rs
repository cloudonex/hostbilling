mod support;

use app::models::User;
use laravel::db;
use laravel::mail;
use laravel::testing::prelude::*;

async fn placed_order(app: &Application) -> laravel::Result<(User, i64, i64, i64)> {
    let cart = support::cart_with_plan(app, "starter").await?;
    let key = support::first_item_key(&cart).await?;
    let client = User::factory().create().await?;

    app.put(format!("/cart/{cart}/items/{key}"))
        .form([("domain_mode", "existing"), ("domain", "shop.example.net")])
        .await;
    app.post(format!("/cart/{cart}/checkout"))
        .acting_as(&client)
        .form([("payment_method", "manual"), ("accept_terms", "true")])
        .await
        .assert_redirect();

    let row = db::query!(
        "SELECT o.id AS order_id, o.invoice_id, s.id AS service_id FROM orders o JOIN services s ON s.order_id = o.id"
    )
    .select_one()
    .await?
    .expect("an order");

    Ok((
        client,
        row.try_get("order_id")?,
        row.try_get::<Option<i64>>("invoice_id")?.expect("invoice"),
        row.try_get("service_id")?,
    ))
}

#[laravel::test]
async fn the_admin_area_is_hidden_from_clients(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;

    app.get("/admin").await.assert_redirect_to("/login");
    app.get("/admin").acting_as(&client).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn staff_can_take_a_manual_payment_accept_and_activate_an_order(app: Application) -> laravel::Result<()> {
    let (client, order_id, invoice_id, service_id) = placed_order(&app).await?;
    let admin = User::factory().admin().create().await?;
    let mail = mail::fake();
    let total: i64 = db::query!("SELECT total FROM invoices WHERE id = {invoice_id}")
        .scalar()
        .await?
        .unwrap_or(0);
    let amount = total.to_string();

    app.post(format!("/admin/invoices/{invoice_id}/payments"))
        .acting_as(&admin)
        .form([("amount", amount.as_str()), ("gateway", "bank"), ("reference", "TRX-1")])
        .await
        .assert_redirect();
    app.assert_database_has("invoices", json!({ "id": invoice_id, "status": "paid" }))
        .await;

    app.post(format!("/admin/orders/{order_id}/acceptance"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.assert_database_has("services", json!({ "id": service_id, "status": "pending" }))
        .await;

    app.post(format!("/admin/services/{service_id}/activation"))
        .acting_as(&admin)
        .from(&format!("/admin/services/{service_id}"))
        .form([
            ("username", "shopuser"),
            ("password", "s3cret-pass"),
            ("access_details", "cPanel: https://panel.example.net"),
            ("send_email", "true"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "services",
        json!({ "id": service_id, "status": "active", "username": "shopuser" }),
    )
    .await;
    mail.assert_queued_where::<app::mail::Notice>(|message| message.has_to(&client.email));

    let page = app
        .get(format!("/client/services/{service_id}"))
        .acting_as(&client)
        .await;
    page.assert_ok();
    assert!(
        page.text().contains("s3cret-pass"),
        "the client sees their access details"
    );

    Ok(())
}

#[laravel::test]
async fn payments_cannot_be_recorded_on_cancelled_invoices(app: Application) -> laravel::Result<()> {
    let (_, order_id, invoice_id, _) = placed_order(&app).await?;
    let admin = User::factory().admin().create().await?;

    app.post(format!("/admin/orders/{order_id}/cancellation"))
        .acting_as(&admin)
        .form([("status", "cancelled")])
        .await
        .assert_redirect();
    app.assert_database_has("invoices", json!({ "id": invoice_id, "status": "cancelled" }))
        .await;

    app.post(format!("/admin/invoices/{invoice_id}/payments"))
        .acting_as(&admin)
        .from(&format!("/admin/invoices/{invoice_id}"))
        .form([("amount", "100"), ("gateway", "bank")])
        .await
        .assert_redirect_back_with_errors(&["amount"]);

    Ok(())
}
