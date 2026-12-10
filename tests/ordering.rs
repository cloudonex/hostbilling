mod support;

use app::models::User;
use app::seeders;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_storefront_lists_hosting_groups(app: Application) {
    app.seed(seeders::database).await;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Site/Page")
        .has("context.groups");
    app.get("/hosting/shared-hosting")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Store/Group")
        .has("products");
}

#[laravel::test]
async fn checkout_requires_a_domain_for_hosting(app: Application) -> laravel::Result<()> {
    let cart = support::cart_with_plan(&app, "starter").await?;
    let client = User::factory().create().await?;

    app.post(format!("/cart/{cart}/checkout"))
        .acting_as(&client)
        .from(&format!("/cart/{cart}"))
        .form([("payment_method", "manual"), ("accept_terms", "true")])
        .await
        .assert_redirect_back_with_errors(&["domain"]);

    app.assert_database_count("orders", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_guest_can_register_and_order_with_manual_payment(app: Application) -> laravel::Result<()> {
    let cart = support::cart_with_plan(&app, "starter").await?;
    let key = support::first_item_key(&cart).await?;

    app.put(format!("/cart/{cart}/items/{key}"))
        .form([("domain_mode", "existing"), ("domain", "my-site.com")])
        .await
        .assert_redirect_to(format!("/cart/{cart}"));

    app.post(format!("/cart/{cart}/checkout"))
        .form([
            ("payment_method", "manual"),
            ("account", "register"),
            ("name", "Ada Lovelace"),
            ("email", "ada@example.org"),
            ("password", "correct-horse"),
            ("accept_terms", "true"),
        ])
        .await
        .assert_redirect_contains("/client/invoices/");

    app.assert_database_has("users", json!({ "email": "ada@example.org", "role": "client" }))
        .await;
    app.assert_database_has("services", json!({ "domain": "my-site.com", "status": "pending" }))
        .await;
    app.assert_database_has("orders", json!({ "status": "pending", "payment_method": "manual" }))
        .await;
    app.assert_database_has("invoices", json!({ "status": "unpaid" })).await;

    let completed: Option<bool> = db::query!("SELECT completed_at IS NOT NULL FROM carts WHERE id = {cart}::uuid")
        .scalar()
        .await?;
    assert_eq!(completed, Some(true));

    Ok(())
}

#[laravel::test]
async fn clients_cannot_open_other_clients_services(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let product: Option<i64> = db::query!("SELECT id FROM products WHERE slug = 'starter'")
        .scalar()
        .await?;
    let owner_id = owner.id as i64;
    let service_id = db::query!(
        "INSERT INTO services (user_id, product_id, status, billing_cycle, first_amount, recurring_amount, admin_notes)
         VALUES ({owner_id}, {product}, 'active', 'monthly', 500, 500, 'staff only') RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("service id");

    app.get(format!(
        "/client/services/{}",
        app::support::keys::service_key(service_id).await?
    ))
    .acting_as(&stranger)
    .await
    .assert_not_found();

    let page = app
        .get(format!(
            "/client/services/{}",
            app::support::keys::service_key(service_id).await?
        ))
        .acting_as(&owner)
        .await;
    page.assert_ok();
    assert!(
        !page.text().contains("staff only"),
        "admin notes must not reach the client"
    );

    Ok(())
}
