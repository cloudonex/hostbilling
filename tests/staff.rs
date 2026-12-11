use app::models::User;
use laravel::db;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn role(name: &str, permissions: Value) -> laravel::Result<i64> {
    let id: Option<i64> =
        db::query!("INSERT INTO roles (name, permissions) VALUES ({name}, {permissions}) RETURNING id")
            .scalar()
            .await?;

    Ok(id.expect("inserted"))
}

async fn role_key(name: &str) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM roles WHERE name = {name}")
        .scalar()
        .await?;

    Ok(key.expect("role exists"))
}

#[laravel::test]
async fn a_role_limits_what_staff_can_reach(app: Application) -> laravel::Result<()> {
    let helpdesk = role("Helpdesk", json!(["clients.view"])).await?;
    let member = User::factory().staff(helpdesk).create().await?;
    let client = User::factory().create().await?;

    app.get("/admin")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.access.administrator", false)
        .equals("auth.access.permissions", json!(["clients.view"]))
        .equals("finances", false);
    app.get("/admin/clients").acting_as(&member).await.assert_ok();
    app.get(format!("/admin/clients/{}", client.uuid))
        .acting_as(&member)
        .await
        .assert_ok();

    app.get("/admin/invoices").acting_as(&member).await.assert_forbidden();
    app.get("/admin/settings").acting_as(&member).await.assert_forbidden();
    app.get(format!("/admin/clients/{}/edit", client.uuid))
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.post(format!("/admin/clients/{}/impersonation", client.uuid))
        .acting_as(&member)
        .await
        .assert_forbidden();
    // Only administrators manage staff and roles, so no role can widen itself.
    app.get("/admin/staff").acting_as(&member).await.assert_forbidden();
    app.post("/admin/roles")
        .acting_as(&member)
        .json(json!({ "name": "Everything", "permissions": ["settings.manage"] }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn administrators_add_roles_and_staff(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/admin/roles")
        .acting_as(&admin)
        .json(json!({
            "name": "Sales",
            "description": "Quotes and orders",
            "permissions": ["quotes.manage", "quotes.view", "made.up", "quotes.view"],
        }))
        .await
        .assert_redirect_to("/admin/roles");
    let permissions: Option<Value> = db::query!("SELECT permissions FROM roles WHERE name = 'Sales'")
        .scalar()
        .await?;
    assert_eq!(permissions, Some(json!(["quotes.manage", "quotes.view"])));
    app.post("/admin/roles")
        .acting_as(&admin)
        .from("/admin/roles/create")
        .json(json!({ "name": "sales" }))
        .await
        .assert_invalid(&["name"]);

    let sales: Option<i64> = db::query!("SELECT id FROM roles WHERE name = 'Sales'").scalar().await?;
    app.post("/admin/staff")
        .acting_as(&admin)
        .json(json!({
            "name": "Sam Seller",
            "email": "Sam@Example.com",
            "password": "a-long-password",
            "role_id": sales,
            "status": "active",
        }))
        .await
        .assert_redirect_to("/admin/staff");
    app.assert_database_has(
        "users",
        json!({ "email": "sam@example.com", "role": "admin", "staff_role_id": sales }),
    )
    .await;

    let signed_in = app
        .post("/admin/login")
        .json(json!({ "email": "sam@example.com", "password": "a-long-password" }))
        .await;
    app.get("/admin/quotes").with_cookies_from(&signed_in).await.assert_ok();
    app.get("/admin/clients")
        .with_cookies_from(&signed_in)
        .await
        .assert_forbidden();

    // Staff aren't clients: they stay out of the client list and client pages.
    let sam: Option<Uuid> = db::query!("SELECT uuid FROM users WHERE email = 'sam@example.com'")
        .scalar()
        .await?;
    app.get(format!("/admin/clients/{}", sam.expect("created")))
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_administrator_role_and_roles_in_use_stay(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let administrator = role_key("Administrator").await?;

    app.put(format!("/admin/roles/{administrator}"))
        .acting_as(&admin)
        .json(json!({ "name": "Nobody", "permissions": [] }))
        .await
        .assert_forbidden();
    app.delete(format!("/admin/roles/{administrator}"))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    let support = role_key("Support").await?;
    let support_id: Option<i64> = db::query!("SELECT id FROM roles WHERE uuid = {support}")
        .scalar()
        .await?;
    User::factory().staff(support_id.unwrap()).create().await?;
    app.delete(format!("/admin/roles/{support}"))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/roles");
    app.assert_database_has("roles", json!({ "name": "Support" })).await;

    let billing = role_key("Billing").await?;
    app.delete(format!("/admin/roles/{billing}"))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/roles");
    app.assert_database_missing("roles", json!({ "name": "Billing" })).await;

    Ok(())
}

#[laravel::test]
async fn administrators_cant_lock_themselves_out(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let support: Option<i64> = db::query!("SELECT id FROM roles WHERE name = 'Support'")
        .scalar()
        .await?;
    let edit = format!("/admin/staff/{}/edit", admin.uuid);
    let save = |status: &str, role_id: i64| {
        app.put(format!("/admin/staff/{}", admin.uuid))
            .acting_as(&admin)
            .from(&edit)
            .json(json!({ "name": admin.name, "email": admin.email, "role_id": role_id, "status": status }))
    };

    save("active", support.unwrap()).await.assert_invalid(&["role_id"]);
    save("inactive", 1).await.assert_invalid(&["role_id"]);
    save("active", 1).await.assert_redirect_to("/admin/staff");

    Ok(())
}

#[laravel::test]
async fn switched_off_staff_are_shut_out(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().admin().create().await?;
    let signed_in = app
        .post("/admin/login")
        .json(json!({ "email": member.email, "password": "password" }))
        .await;
    app.get("/admin").with_cookies_from(&signed_in).await.assert_ok();

    app.put(format!("/admin/staff/{}", member.uuid))
        .acting_as(&admin)
        .json(json!({ "name": member.name, "email": member.email, "role_id": 1, "status": "inactive" }))
        .await
        .assert_redirect_to("/admin/staff");

    app.get("/admin").with_cookies_from(&signed_in).await.assert_not_found();
    app.post("/admin/login")
        .from("/admin/login")
        .json(json!({ "email": member.email, "password": "password" }))
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

/// Unmapped admin routes fall back to administrators only. That's safe, but a new page would be closed to every
/// role by accident, so each route must get a deliberate line in `permissions::required`.
#[test]
fn every_admin_route_names_what_it_needs() {
    use app::support::permissions::{Needs, required};

    let source: String = std::fs::read_to_string("src/routes/admin.rs")
        .unwrap()
        .split_whitespace()
        .collect();
    // Only administrators manage staff and roles, and the custom code that runs in visitors' browsers.
    let administrators_only = ["/staff", "/roles", "/settings/custom-code"];
    let mut unmapped = Vec::new();

    for method in ["get", "post", "put", "patch", "delete"] {
        for part in source.split(&format!(".{method}(\"")).skip(1) {
            let route = part.split('"').next().unwrap();
            if administrators_only.iter().any(|prefix| route.starts_with(prefix)) {
                continue;
            }
            let path = format!("/admin{route}")
                .split('/')
                .map(|segment| if segment.starts_with('{') { "1" } else { segment })
                .collect::<Vec<_>>()
                .join("/");
            if required(&method.to_uppercase(), &path) == Needs::Administrator {
                unmapped.push(format!("{} /admin{route}", method.to_uppercase()));
            }
        }
    }

    assert!(
        unmapped.is_empty(),
        "give these a line in permissions::required: {unmapped:#?}"
    );
}

#[laravel::test]
async fn staff_keep_their_own_profile(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/admin/profile").acting_as(&admin).await.assert_ok();
    app.put("/admin/profile")
        .acting_as(&admin)
        .json(json!({ "name": "Alex Morgan", "locale": "de" }))
        .await
        .assert_redirect_to("/admin/profile");

    let saved = User::query()
        .filter(User::id.eq(admin.id))
        .first()
        .await?
        .expect("admin");
    assert_eq!(saved.name, "Alex Morgan");
    assert_eq!(saved.locale.as_deref(), Some("de"));

    app.put("/admin/profile")
        .acting_as(&admin)
        .json(json!({ "name": "Alex Morgan", "locale": "xx" }))
        .await
        .assert_invalid(&["locale"]);

    let client = User::factory().create().await?;
    app.get("/admin/profile").acting_as(&client).await.assert_not_found();

    Ok(())
}
