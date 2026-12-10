mod support;

use app::actions::provisioning;
use app::models::{Server, Service, User};
use app::services::modules;
use laravel::db;
use laravel::http::{Method, client};
use laravel::mail;
use laravel::testing::prelude::*;

const APP_ID: &str = "0b7c2f7e-1111-4a5b-9c3d-2e4f5a6b7c8d";
const SERVER_ID: &str = "9a8b7c6d-2222-4e5f-8a9b-0c1d2e3f4a5b";

/// A starter plan sold as HostBilling on an Aeflow server, and an unprovisioned order for it.
async fn aeflow_service(app: &Application, client: &User) -> laravel::Result<i64> {
    app.seed(app::seeders::database).await;
    let token = laravel::crypt::encrypt_string("aeflow-token")?;
    let server_id = db::query!(
        "INSERT INTO servers (name, module, hostname, ip_address, username, secret, secure, nameservers, active)
         VALUES ('Aeflow web-1', 'aeflow', 'panel.example.test', '203.0.113.7', {SERVER_ID}, {token}, true, '[]', true)
         RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("server");
    let product_id: i64 = db::query!("SELECT id FROM products WHERE slug = 'starter'")
        .scalar()
        .await?
        .expect("starter plan");
    let config = json!({ "package": "https://github.com/cloudonex/hostbilling" });
    db::query!(
        "UPDATE products SET module = 'aeflow', server_id = {server_id}, module_config = {config}
         WHERE id = {product_id}"
    )
    .update()
    .await?;

    let answers = json!({ "APP_NAME": "Acme Hosting", "notes": null });
    let options = json!({});
    let id = db::query!(
        "INSERT INTO services (user_id, product_id, domain, billing_cycle, first_amount, recurring_amount, options, quantity, custom_fields)
         VALUES ({client.id}, {product_id}, 'billing.acme.test', 'monthly', 500, 500, {options}, 1, {answers}) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("service");

    Ok(id)
}

#[laravel::test]
async fn a_paid_order_becomes_an_application_on_aeflow(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;
    let id = aeflow_service(&app, &client).await?;
    let _mail = mail::fake();
    let http = client::fake()
        .with(
            "panel.example.test/api/v1/repository-manifest*",
            json!({ "found": true, "plan": { "kind": "laravel_rust", "inputs": [] } }),
        )
        .with(
            "panel.example.test/api/v1/applications",
            json!({ "application": { "id": APP_ID } }),
        );

    provisioning::provision(id).await?;

    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.url() == "https://panel.example.test/api/v1/applications"
            && request.has_header("authorization", "Bearer aeflow-token")
            && request.data()["server_id"] == SERVER_ID
            && request.data()["domain"] == "billing.acme.test"
            && request.data()["kind"] == "laravel_rust"
            && request.data()["repository"] == "https://github.com/cloudonex/hostbilling"
            && request.data()["apply_manifest"] == true
            && request.data()["deploy"] == true
            && request.data()["inputs"] == json!({ "APP_NAME": "Acme Hosting" })
    });
    let service = Service::find(id).await?.expect("service");
    assert_eq!(service.status, "active");
    assert_eq!(service.remote_id.as_deref(), Some(APP_ID));
    assert_eq!(service.access_details.as_deref(), Some("https://billing.acme.test"));
    assert_eq!(service.username, None);

    Ok(())
}

#[laravel::test]
async fn a_repository_without_a_file_fails_the_setup(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;
    let id = aeflow_service(&app, &client).await?;
    let http = client::fake().with(
        "panel.example.test/api/v1/repository-manifest*",
        json!({ "found": false, "error": "cloudonex/hostbilling has no deploy.aeflow.json on the main branch, or it is private." }),
    );

    let error = provisioning::provision(id).await.unwrap_err();
    assert!(error.to_string().contains("no deploy.aeflow.json"), "{error}");
    http.assert_not_sent(|request| request.method() == Method::POST);
    assert_eq!(Service::find(id).await?.expect("service").status, "pending");

    Ok(())
}

#[laravel::test]
async fn suspending_pauses_the_application_and_terminating_deletes_it(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;
    let id = aeflow_service(&app, &client).await?;
    db::query!(
        "UPDATE services SET status = 'active', remote_id = {APP_ID},
            server_id = (SELECT id FROM servers WHERE module = 'aeflow') WHERE id = {id}"
    )
    .update()
    .await?;
    let http = client::fake().with("panel.example.test/*", json!({ "paused": true }));

    provisioning::run_action(id, "suspend", Some("Overdue")).await?;
    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.url() == format!("https://panel.example.test/api/v1/applications/{APP_ID}/pause")
    });
    assert_eq!(Service::find(id).await?.expect("service").status, "suspended");

    provisioning::run_action(id, "unsuspend", None).await?;
    http.assert_sent(|request| {
        request.method() == Method::DELETE
            && request.url() == format!("https://panel.example.test/api/v1/applications/{APP_ID}/pause")
    });

    drop(http);
    let http = client::fake().with(
        "panel.example.test/*",
        client::response().status(404).json(json!({ "message": "Not Found" })),
    );
    provisioning::run_action(id, "terminate", None).await?;
    http.assert_sent(|request| {
        request.method() == Method::DELETE
            && request.url() == format!("https://panel.example.test/api/v1/applications/{APP_ID}")
    });
    assert_eq!(Service::find(id).await?.expect("service").status, "terminated");

    Ok(())
}

#[laravel::test]
async fn clients_see_the_application_and_its_welcome_link(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;
    let id = aeflow_service(&app, &client).await?;
    db::query!(
        "UPDATE services SET status = 'active', remote_id = {APP_ID},
            server_id = (SELECT id FROM servers WHERE module = 'aeflow') WHERE id = {id}"
    )
    .update()
    .await?;
    let welcome = "https://billing.acme.test/setup/0123456789abcdef0123456789";
    let _http = client::fake().with(
        format!("panel.example.test/api/v1/applications/{APP_ID}").as_str(),
        json!({ "application": {
            "status": "active", "paused": false, "current_deployment": { "id": "d" },
            "welcome": { "label": "Create your administrator account", "url": welcome }
        } }),
    );

    app.get(format!(
        "/client/services/{}",
        app::support::keys::service_key(id).await?
    ))
    .acting_as(&client)
    .await
    .assert_ok()
    .assert_inertia()
    .equals("access.application.state", json!("live"))
    .equals("access.application.welcome.url", json!(welcome))
    .equals("access.hostname", json!(null));

    Ok(())
}

#[laravel::test]
async fn admins_add_an_aeflow_server_and_test_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let http = client::fake().with(
        format!("panel.example.test/api/v1/servers/{SERVER_ID}").as_str(),
        json!({ "server": { "name": "web-1", "status": "active" } }),
    );

    // The form always sends its two nameserver boxes, blank or not.
    app.post("/admin/servers")
        .acting_as(&admin)
        .json(json!({
            "name": "Aeflow web-1", "module": "aeflow", "hostname": "https://panel.example.test/",
            "ip_address": null, "username": SERVER_ID, "secret": "aeflow-token", "port": null,
            "secure": true, "max_accounts": null, "nameservers": ["", ""], "active": true
        }))
        .await
        .assert_redirect_to("/admin/servers");
    let id: i64 = db::query!("SELECT id FROM servers WHERE module = 'aeflow'")
        .scalar()
        .await?
        .expect("server");

    app.post(format!(
        "/admin/servers/{}/test",
        app::support::keys::server_key(id).await?
    ))
    .acting_as(&admin)
    .await
    .assert_redirect_to("/admin/servers");
    http.assert_sent(|request| {
        request.url() == format!("https://panel.example.test/api/v1/servers/{SERVER_ID}")
            && request.has_header("authorization", "Bearer aeflow-token")
    });
    let server = Server::find(id).await?.expect("server");
    assert_eq!(
        modules::test_connection(&server).await?,
        "Connected to Aeflow: server web-1 is active."
    );

    Ok(())
}
