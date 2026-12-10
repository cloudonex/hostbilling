use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

const WEBSITE_HEAD: &str = "<script>window.siteTag = 'G-SITE';</script>";
const WEBSITE_BODY: &str = "<script src=\"https://chat.example.com/site.js\"></script>";
const PORTAL_HEAD: &str = "<script>window.portalTag = 'G-PORTAL';</script>";

async fn save(app: &Application, admin: &User) {
    app.put("/admin/settings/custom-code")
        .acting_as(admin)
        .json(json!({
            "website_head": WEBSITE_HEAD,
            "website_body": WEBSITE_BODY,
            "portal_head": PORTAL_HEAD,
            "portal_body": "",
        }))
        .await
        .assert_redirect_to("/admin/settings/custom-code");
}

#[laravel::test]
async fn each_area_gets_its_own_code_and_the_admin_none(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;
    save(&app, &admin).await;

    // Written into the document as is, so the scripts run.
    app.get("/")
        .await
        .assert_ok()
        .assert_see_html(WEBSITE_HEAD)
        .assert_see_html(WEBSITE_BODY)
        .assert_see_html(r#"<meta name="custom-code-area" content="website">"#)
        .assert_dont_see_html(PORTAL_HEAD);
    app.get("/login")
        .await
        .assert_see_html(PORTAL_HEAD)
        .assert_dont_see_html(WEBSITE_HEAD);
    app.get("/client")
        .acting_as(&client)
        .await
        .assert_see_html(PORTAL_HEAD)
        .assert_dont_see_html(WEBSITE_BODY);
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_see_html(r#"<meta name="custom-code-area" content="admin">"#)
        .assert_dont_see_html(WEBSITE_HEAD)
        .assert_dont_see_html(PORTAL_HEAD);

    Ok(())
}

#[laravel::test]
async fn pages_without_custom_code_are_unchanged(app: Application) -> laravel::Result<()> {
    app.get("/").await.assert_ok().assert_dont_see_html("custom-code-area");

    Ok(())
}

#[laravel::test]
async fn only_administrators_change_custom_code(app: Application) -> laravel::Result<()> {
    let role: Option<i64> =
        db::query!("INSERT INTO roles (name, permissions) VALUES ('Settings', '[\"settings.manage\"]') RETURNING id")
            .scalar()
            .await?;
    let manager = User::factory().staff(role.expect("role")).create().await?;

    app.get("/admin/settings").acting_as(&manager).await.assert_ok();
    app.get("/admin/settings/custom-code")
        .acting_as(&manager)
        .await
        .assert_forbidden();
    app.put("/admin/settings/custom-code")
        .acting_as(&manager)
        .json(json!({ "website_head": "<script>steal()</script>" }))
        .await
        .assert_forbidden();

    Ok(())
}
