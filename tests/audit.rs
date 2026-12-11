use app::models::User;
use app::support::audit;
use laravel::db;
use laravel::testing::prelude::*;

#[derive(Debug, PartialEq)]
struct Logged {
    actor: String,
    client: Option<String>,
    action: String,
    subject: Option<String>,
    detail: Option<String>,
}

async fn logged() -> laravel::Result<Vec<Logged>> {
    let rows = db::query!("SELECT actor_name, client_name, action, subject, detail FROM audit_logs ORDER BY id")
        .select()
        .await?;

    Ok(rows
        .iter()
        .map(|row| Logged {
            actor: row.try_get("actor_name").unwrap(),
            client: row.try_get("client_name").unwrap(),
            action: row.try_get("action").unwrap(),
            subject: row.try_get("subject").unwrap(),
            detail: row.try_get("detail").unwrap(),
        })
        .collect())
}

fn client_profile(name: &str, email: &str) -> serde_json::Value {
    json!({ "name": name, "email": email, "role": "client", "status": "active" })
}

#[laravel::test]
async fn staff_changes_are_recorded_with_what_they_were_about(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;

    app.get("/admin/clients").acting_as(&admin).await.assert_ok();
    // Refused by validation: nothing changed, nothing recorded.
    app.put(format!("/admin/clients/{}", client.uuid))
        .acting_as(&admin)
        .from(&format!("/admin/clients/{}/edit", client.uuid))
        .form([
            ("name", ""),
            ("email", "not-an-email"),
            ("role", "client"),
            ("status", "active"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    assert_eq!(logged().await?, vec![]);

    app.put(format!("/admin/clients/{}", client.uuid))
        .acting_as(&admin)
        .json(client_profile("Ada Lovelace", "ada@example.org"))
        .await
        .assert_redirect();

    let entries = logged().await?;
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].actor, admin.name);
    assert_eq!(entries[0].action, "client.updated");
    // Named as it was before the change.
    assert_eq!(entries[0].subject.as_deref(), Some(client.name.as_str()));
    assert_eq!(entries[0].client, None);

    Ok(())
}

#[laravel::test]
async fn work_done_as_a_client_is_recorded_against_the_admin(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;

    let started = app
        .post(format!("/admin/clients/{}/impersonation", client.uuid))
        .acting_as(&admin)
        .await;
    app.put("/client/account")
        .with_cookies_from(&started)
        .json(json!({ "name": "Changed By Staff", "email": client.email }))
        .await;
    app.delete("/impersonation").with_cookies_from(&started).await;

    let entries = logged().await?;
    let actions: Vec<&str> = entries.iter().map(|entry| entry.action.as_str()).collect();
    assert_eq!(
        actions,
        [
            "client.impersonated",
            "client.profile_updated",
            "client.impersonation_ended"
        ],
        "{entries:?}"
    );
    assert!(entries.iter().all(|entry| entry.actor == admin.name));
    assert_eq!(entries[1].client.as_deref(), Some(client.name.as_str()));

    Ok(())
}

#[laravel::test]
async fn clients_on_their_own_are_not_audited(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;

    app.put("/client/account")
        .acting_as(&client)
        .json(json!({ "name": "Client Themselves", "email": client.email }))
        .await;
    app.put("/locale")
        .acting_as(&client)
        .json(json!({ "locale": "en" }))
        .await;

    assert_eq!(logged().await?, vec![]);

    Ok(())
}

#[laravel::test]
async fn staff_sign_ins_are_recorded(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;

    for (user, page) in [(&admin, "/admin/login"), (&client, "/login")] {
        app.post(page)
            .json(json!({ "email": user.email, "password": "password" }))
            .await
            .assert_redirect();
    }

    let entries = logged().await?;
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].action, "auth.login");
    assert_eq!(entries[0].actor, admin.name);

    Ok(())
}

#[laravel::test]
async fn service_commands_say_what_ran(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;
    app.seed(app::seeders::database).await;
    let product_id: i64 = db::query!("SELECT id FROM products WHERE module = 'manual' ORDER BY id LIMIT 1")
        .scalar()
        .await?
        .expect("a product");
    let options = json!({});
    let id = db::query!(
        "INSERT INTO services (user_id, product_id, status, billing_cycle, first_amount, recurring_amount, options, quantity, custom_fields)
         VALUES ({client.id}, {product_id}, 'active', 'monthly', 100, 100, {options}, 1, {options}) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("service");

    app.post(format!(
        "/admin/services/{}/commands",
        app::support::keys::service_key(id).await?
    ))
    .acting_as(&admin)
    .json(json!({ "action": "suspend", "reason": "Abuse report" }))
    .await
    .assert_redirect();

    let entries = logged().await?;
    let command = entries.last().expect("an entry");
    assert_eq!(command.action, "service.command");
    assert_eq!(command.detail.as_deref(), Some("suspend (Abuse report)"));

    Ok(())
}

/// A new route that changes something must get a line in `audit::describe`, or its entries say only "Made a
/// change".
#[test]
fn every_route_that_changes_something_is_described() {
    let files = [
        ("src/routes/admin.rs", "/admin"),
        ("src/routes/client.rs", "/client"),
        ("src/routes/web.rs", ""),
    ];
    // Nobody is signed in before these, so they never make an entry (staff sign-ins are recorded by `login`).
    let unaudited = ["/register", "/setup/{token}"];
    let mut missing = Vec::new();

    for (file, prefix) in files {
        let source: String = std::fs::read_to_string(file).unwrap().split_whitespace().collect();
        for method in ["post", "put", "patch", "delete"] {
            for part in source.split(&format!(".{method}(\"")).skip(1) {
                let route = part.split('"').next().unwrap();
                if unaudited.contains(&route) {
                    continue;
                }
                let path = format!("{prefix}{route}")
                    .split('/')
                    .map(|segment| if segment.starts_with('{') { "1" } else { segment })
                    .collect::<Vec<_>>()
                    .join("/");
                let method = method.to_uppercase();
                if audit::describe(&method, &path).0 == "other" {
                    missing.push(format!("{method} {prefix}{route}"));
                }
            }
        }
    }

    assert!(missing.is_empty(), "add these to audit::describe: {missing:#?}");
}

#[laravel::test]
async fn only_staff_can_read_the_audit_log(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;

    app.get("/admin/audit-log").acting_as(&client).await.assert_not_found();
    app.get("/admin/audit-log").acting_as(&admin).await.assert_ok();

    Ok(())
}
