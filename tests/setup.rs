use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

const TOKEN: &str = "a-long-random-setup-token-0123456789";

fn app_with_token() -> Application {
    app::testing::configure().with_env("SETUP_TOKEN", TOKEN).create()
}

fn form() -> serde_json::Value {
    json!({ "name": "Owner", "email": "Owner@Example.com", "password": "correct horse", "password_confirmation": "correct horse" })
}

#[laravel::test(app = app_with_token)]
async fn the_token_holder_creates_the_first_admin(app: Application) -> laravel::Result<()> {
    app.get(format!("/setup/{TOKEN}"))
        .await
        .assert_inertia()
        .component("Auth/Setup");

    app.post(format!("/setup/{TOKEN}"))
        .json(form())
        .await
        .assert_redirect_to("/admin");

    let role: Option<String> = db::query!("SELECT role FROM users WHERE email = 'owner@example.com'")
        .scalar()
        .await?;
    assert_eq!(role.as_deref(), Some("admin"));

    // Once an administrator exists, setup is gone.
    app.get(format!("/setup/{TOKEN}")).await.assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_token)]
async fn setup_closes_once_an_admin_exists(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.get(format!("/setup/{TOKEN}")).await.assert_not_found();
    app.post(format!("/setup/{TOKEN}"))
        .json(form())
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_token)]
async fn a_wrong_token_finds_nothing(app: Application) -> laravel::Result<()> {
    app.get("/setup/guess").await.assert_not_found();
    app.post("/setup/a-long-random-setup-token-0123456780")
        .json(form())
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn setup_needs_a_configured_token(app: Application) -> laravel::Result<()> {
    app.get("/setup/anything").await.assert_not_found();

    Ok(())
}
