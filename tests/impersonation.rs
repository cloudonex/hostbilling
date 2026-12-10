use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

async fn last_activity(user_id: u64) -> laravel::Result<Option<(String, Option<i64>)>> {
    let id = user_id as i64;
    let row = db::query!("SELECT action, actor_id FROM activity_log WHERE user_id = {id} ORDER BY id DESC LIMIT 1")
        .select_one()
        .await?;

    Ok(row.map(|row| (row.try_get("action").unwrap(), row.try_get("actor_id").unwrap())))
}

#[laravel::test]
async fn admins_sign_in_as_a_client_and_come_back(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;

    let started = app
        .post(format!("/admin/clients/{}/impersonation", client.uuid))
        .acting_as(&admin)
        .await;
    started.assert_redirect_to("/client");
    assert_eq!(
        last_activity(client.id).await?,
        Some(("client.impersonated".to_owned(), Some(admin.id as i64)))
    );

    app.get("/client")
        .with_cookies_from(&started)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.user.email", json!(client.email))
        .equals("auth.impersonator.name", json!(admin.name));
    // While signed in as the client, the admin area is closed.
    app.get("/admin").with_cookies_from(&started).await.assert_not_found();

    let back = app.delete("/impersonation").with_cookies_from(&started).await;
    back.assert_redirect_to(format!("/admin/clients/{}", client.uuid));
    app.get("/admin")
        .with_cookies_from(&back)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.user.email", json!(admin.email))
        .equals("auth.impersonator", json!(null));

    Ok(())
}

#[laravel::test]
async fn logging_out_as_the_client_returns_to_the_admin(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;

    let started = app
        .post(format!("/admin/clients/{}/impersonation", client.uuid))
        .acting_as(&admin)
        .await;
    let back = app.post("/logout").with_cookies_from(&started).await;
    back.assert_redirect_to(format!("/admin/clients/{}", client.uuid));
    app.get("/admin").with_cookies_from(&back).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn only_admins_sign_in_as_clients_and_never_as_admins(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let other_admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;
    let someone = User::factory().create().await?;

    // Client pages never resolve to staff accounts.
    app.post(format!("/admin/clients/{}/impersonation", other_admin.uuid))
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.post(format!("/admin/clients/{}/impersonation", client.uuid))
        .acting_as(&someone)
        .await
        .assert_not_found();

    // A client's own session can't "come back" to an admin it never was.
    app.delete("/impersonation")
        .acting_as(&client)
        .await
        .assert_redirect_to("/client");
    app.get("/admin").acting_as(&client).await.assert_not_found();

    Ok(())
}
