mod support;

use app::actions::{invoices, renewals};
use app::models::{Service, User};
use laravel::db;
use laravel::mail;
use laravel::testing::prelude::*;

async fn invoice_for(service_id: i64) -> laravel::Result<(i64, i64)> {
    let row = db::query!(
        "SELECT i.id, i.total FROM invoices i JOIN invoice_items ii ON ii.invoice_id = i.id
         WHERE ii.related_kind = 'service' AND ii.related_id = {service_id}"
    )
    .select_one()
    .await?
    .expect("invoice");

    Ok((row.try_get("id")?, row.try_get("total")?))
}

async fn only_service() -> laravel::Result<Service> {
    let id: Option<i64> = db::query!("SELECT id FROM services ORDER BY id DESC LIMIT 1")
        .scalar()
        .await?;

    Ok(Service::find(id.expect("a service")).await?.expect("service"))
}

#[laravel::test]
async fn store_groups_live_under_store_and_hosting_links_redirect(app: Application) -> laravel::Result<()> {
    support::cart_with_plan(&app, "starter").await?;

    app.get("/store/services")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Store/Group")
        .equals("group.storefront", json!("store"));
    app.get("/hosting/services").await.assert_redirect_to("/store/services");
    app.get("/store/shared-hosting")
        .await
        .assert_redirect_to("/hosting/shared-hosting");

    Ok(())
}

#[laravel::test]
async fn a_one_time_service_needs_its_questions_answered_and_never_renews(app: Application) -> laravel::Result<()> {
    let cart = support::cart_with_plan(&app, "website-design").await?;
    let key = support::first_item_key(&cart).await?;
    let client = User::factory().create().await?;
    let _mail = mail::fake();

    app.post(format!("/cart/{cart}/checkout"))
        .acting_as(&client)
        .from(&format!("/cart/{cart}"))
        .form([("payment_method", "manual"), ("accept_terms", "true")])
        .await
        .assert_redirect_back_with_errors(&["fields"]);

    app.put(format!("/cart/{cart}/items/{key}"))
        .acting_as(&client)
        .json(json!({ "fields": {
            "business-name": "Acme Bakery",
            "project-brief": "Five pages, warm colours.",
        }}))
        .await;

    app.post(format!("/cart/{cart}/checkout"))
        .acting_as(&client)
        .form([("payment_method", "manual"), ("accept_terms", "true")])
        .await
        .assert_redirect_contains("/client/invoices/");

    let service = only_service().await?;
    assert_eq!(service.billing_cycle, "onetime");
    assert_eq!(service.next_due_date, None);
    assert_eq!(service.recurring_amount, 0);
    assert_eq!(service.first_amount, 49900);
    assert_eq!(
        service.custom_fields,
        json!([
            { "label": "Business name", "value": "Acme Bakery" },
            { "label": "Project brief", "value": "Five pages, warm colours." },
        ])
    );

    let (invoice_id, total) = invoice_for(service.id).await?;
    invoices::apply_payment(invoice_id, "bank", Some("TRX-1"), total, 0, None).await?;

    // Manual delivery: paid but waiting for staff, and the billing run leaves it alone.
    let service = Service::find(service.id).await?.expect("service");
    assert_eq!(service.status, "pending");
    db::query!("UPDATE services SET status = 'active' WHERE id = {service.id}")
        .update()
        .await?;
    assert_eq!(renewals::generate_invoices().await?, 0);

    Ok(())
}

#[laravel::test]
async fn licence_products_assign_one_key_per_seat_when_paid(app: Application) -> laravel::Result<()> {
    let cart = support::cart_with_plan(&app, "siteshield").await?;
    let key = support::first_item_key(&cart).await?;
    let client = User::factory().create().await?;
    let _mail = mail::fake();

    app.put(format!("/cart/{cart}/items/{key}"))
        .acting_as(&client)
        .json(json!({ "quantity": 3, "fields": { "licensed-domain": "acme.test" } }))
        .await;
    app.put(format!("/cart/{cart}/items/{key}"))
        .acting_as(&client)
        .json(json!({ "quantity": 26 }))
        .await
        .assert_invalid(&["quantity"]);

    app.post(format!("/cart/{cart}/checkout"))
        .acting_as(&client)
        .form([("payment_method", "manual"), ("accept_terms", "true")])
        .await
        .assert_redirect_contains("/client/invoices/");

    let service = only_service().await?;
    assert_eq!(service.quantity, 3);
    assert_eq!(service.first_amount, 3 * 4900);
    assert_eq!(service.recurring_amount, 3 * 4900);

    let (invoice_id, total) = invoice_for(service.id).await?;
    invoices::apply_payment(invoice_id, "bank", Some("TRX-2"), total, 0, None).await?;

    let service = Service::find(service.id).await?.expect("service");
    assert_eq!(service.status, "active");
    let keys = service.plain_license_key().expect("licence keys");
    assert_eq!(keys.lines().count(), 3);
    assert!(keys.starts_with("SHLD-DEMO-"));
    assert!(
        !service.license_key.as_deref().unwrap_or_default().contains("SHLD"),
        "keys are stored encrypted"
    );

    let left: Option<i64> = db::query!("SELECT COUNT(*) FROM license_keys WHERE service_id IS NULL")
        .scalar()
        .await?;
    assert_eq!(left, Some(7));

    app.get(format!(
        "/client/services/{}",
        app::support::keys::service_key(service.id).await?
    ))
    .acting_as(&client)
    .await
    .assert_ok()
    .assert_inertia()
    .equals("access.license_keys.0", json!("SHLD-DEMO-0001-KEY"));

    Ok(())
}

#[laravel::test]
async fn an_empty_key_pool_leaves_the_order_for_staff(app: Application) -> laravel::Result<()> {
    let cart = support::cart_with_plan(&app, "siteshield").await?;
    let key = support::first_item_key(&cart).await?;
    let client = User::factory().create().await?;
    let _mail = mail::fake();
    db::query!("DELETE FROM license_keys").delete().await?;

    app.put(format!("/cart/{cart}/items/{key}"))
        .acting_as(&client)
        .json(json!({ "fields": { "licensed-domain": "acme.test" } }))
        .await;
    app.post(format!("/cart/{cart}/checkout"))
        .acting_as(&client)
        .form([("payment_method", "manual"), ("accept_terms", "true")])
        .await
        .assert_redirect_contains("/client/invoices/");

    let service = only_service().await?;
    let (invoice_id, total) = invoice_for(service.id).await?;
    invoices::apply_payment(invoice_id, "bank", Some("TRX-3"), total, 0, None).await?;

    let service = Service::find(service.id).await?.expect("service");
    assert_eq!(service.status, "pending");
    assert_eq!(service.license_key, None);

    Ok(())
}

#[laravel::test]
async fn stock_is_reserved_when_an_order_is_placed(app: Application) -> laravel::Result<()> {
    let cart = support::cart_with_plan(&app, "website-design").await?;
    let key = support::first_item_key(&cart).await?;
    let client = User::factory().create().await?;
    let _mail = mail::fake();
    db::query!("UPDATE products SET stock = 1 WHERE slug = 'website-design'")
        .update()
        .await?;

    app.put(format!("/cart/{cart}/items/{key}"))
        .acting_as(&client)
        .json(json!({ "fields": { "business-name": "Acme", "project-brief": "Brief" } }))
        .await;
    app.post(format!("/cart/{cart}/checkout"))
        .acting_as(&client)
        .form([("payment_method", "manual"), ("accept_terms", "true")])
        .await
        .assert_redirect_contains("/client/invoices/");

    let stock: Option<i32> = db::query!("SELECT stock FROM products WHERE slug = 'website-design'")
        .scalar()
        .await?
        .flatten();
    assert_eq!(stock, Some(0));

    app.get("/order/website-design")
        .acting_as(&client)
        .from("/store/services")
        .await
        .assert_redirect_to("/store/services");

    Ok(())
}

#[laravel::test]
async fn staff_can_add_order_questions_and_licence_keys_to_a_product(app: Application) -> laravel::Result<()> {
    support::cart_with_plan(&app, "starter").await?;
    let admin = User::factory().admin().create().await?;
    let group: Option<i64> = db::query!("SELECT id FROM product_groups WHERE slug = 'services'")
        .scalar()
        .await?;

    app.post("/admin/products")
        .acting_as(&admin)
        .json(json!({
            "group_id": group, "kind": "license", "name": "Theme Pro", "slug": "theme-pro", "features": [],
            "module": "manual", "auto_setup": false, "requires_domain": false, "free_domain": false,
            "hidden": false, "sort": 0, "delivery": "license", "allow_quantity": true, "max_quantity": 5,
            "prices": [{ "cycle": "onetime", "price": 5900, "renew_price": 0, "setup_fee": 0 }],
            "options": [],
            "custom_fields": [
                { "label": "Licence holder", "kind": "text", "required": true },
                { "label": "Licence holder", "kind": "select", "required": false, "choices": ["A", "B"] },
            ],
            "new_license_keys": "KEY-1\nKEY-2\nKEY-1\n\n",
        }))
        .await
        .assert_redirect();

    let fields: Option<serde_json::Value> = db::query!("SELECT custom_fields FROM products WHERE slug = 'theme-pro'")
        .scalar()
        .await?;
    let fields = fields.expect("fields");
    assert_eq!(fields[0]["key"], json!("licence-holder"));
    assert_eq!(fields[1]["key"], json!("licence-holder-2"));

    let keys: Option<i64> = db::query!(
        "SELECT COUNT(*) FROM license_keys k JOIN products p ON p.id = k.product_id WHERE p.slug = 'theme-pro'"
    )
    .scalar()
    .await?;
    assert_eq!(keys, Some(2), "duplicates and blank lines are skipped");

    app.post("/admin/products")
        .acting_as(&admin)
        .json(json!({
            "group_id": group, "kind": "spaceship", "name": "Bad", "slug": "bad", "features": [],
            "module": "manual", "auto_setup": false, "requires_domain": false, "free_domain": false,
            "hidden": false, "sort": 0, "prices": [{ "cycle": "onetime", "price": 1, "renew_price": 0, "setup_fee": 0 }],
            "options": [],
        }))
        .await
        .assert_invalid(&["kind"]);

    Ok(())
}
