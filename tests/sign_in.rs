use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_and_clients_each_have_their_own_sign_in(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;

    app.post("/admin/login")
        .json(json!({ "email": admin.email, "password": "password" }))
        .await
        .assert_redirect_to("/admin");
    app.post("/login")
        .json(json!({ "email": client.email, "password": "password" }))
        .await
        .assert_redirect_to("/client");

    // The wrong page answers as if the password were wrong.
    app.post("/login")
        .from("/login")
        .json(json!({ "email": admin.email, "password": "password" }))
        .await
        .assert_invalid(&["email"]);
    app.post("/admin/login")
        .from("/admin/login")
        .json(json!({ "email": client.email, "password": "password" }))
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn guests_on_admin_pages_reach_the_staff_sign_in(app: Application) -> laravel::Result<()> {
    let first = app.get("/admin/invoices").await;
    first.assert_redirect_to("/login");

    app.get("/login")
        .with_cookies_from(&first)
        .await
        .assert_redirect_to("/admin/login");
    app.get("/admin/login")
        .await
        .assert_inertia()
        .equals("area", json!("admin"));
    app.get("/login").await.assert_inertia().equals("area", json!("client"));

    Ok(())
}

#[laravel::test]
async fn staff_sign_out_to_the_staff_sign_in(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/logout")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/login");

    Ok(())
}
