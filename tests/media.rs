mod support;

use app::models::User;
use laravel::db;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

async fn admin() -> laravel::Result<User> {
    User::factory().admin().create().await
}

#[laravel::test]
async fn staff_upload_public_images_and_private_downloads(app: Application) -> laravel::Result<()> {
    let public = storage::fake("public")?;
    let private = storage::fake("local")?;
    let admin = admin().await?;

    let image = app
        .post("/admin/media")
        .acting_as(&admin)
        .attach("file", Attachment::fake_image("hero.png", 64, 64))
        .await;
    image.assert_ok();
    let image = image.json();
    let url = image["url"].as_str().expect("url").to_owned();
    assert!(url.starts_with("/storage/media/"), "{url}");
    assert_eq!(image["private"], json!(false));
    assert!(image.get("path").is_none(), "storage paths stay on the server");
    public.assert_exists(url.trim_start_matches("/storage/")).await;

    let zip = app
        .post("/admin/media")
        .acting_as(&admin)
        .form([("private", "true")])
        .attach(
            "file",
            Attachment::from_data(b"PK\x03\x04plugin".to_vec(), "plugin.zip"),
        )
        .await;
    zip.assert_ok();
    let zip = zip.json();
    assert_eq!(zip["url"], json!(""));
    assert_eq!(zip["private"], json!(true));
    let path: Option<String> = db::query!("SELECT path FROM media WHERE private").scalar().await?;
    private.assert_exists(&path.expect("private path")).await;

    // Scriptable formats are never published, but may be kept privately.
    app.post("/admin/media")
        .acting_as(&admin)
        .attach(
            "file",
            Attachment::from_data(b"<html><script>alert(1)</script></html>".to_vec(), "page.html"),
        )
        .header("accept", "application/json")
        .await
        .assert_invalid(&["file"]);

    let library = app
        .get("/admin/media-library?kind=private")
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(library["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(library["items"][0]["name"], json!("plugin.zip"));

    app.get("/admin/media")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Media")
        .equals("storage.media_disk", "public");

    Ok(())
}

#[laravel::test]
async fn clients_cannot_reach_the_media_library(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;

    app.post("/admin/media")
        .acting_as(&client)
        .attach("file", Attachment::fake_image("x.png", 8, 8))
        .await
        .assert_not_found();
    app.get("/admin/media-library")
        .acting_as(&client)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn paid_customers_download_private_files_and_no_one_else(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    support::cart_with_plan(&app, "starter").await?;
    let admin = admin().await?;
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;

    let file = app
        .post("/admin/media")
        .acting_as(&admin)
        .form([("private", "true")])
        .attach("file", Attachment::from_data(b"PK\x03\x04theme".to_vec(), "theme.zip"))
        .await
        .json();
    let media_id = file["id"].as_i64().expect("media id");
    db::query!("UPDATE products SET download_media_id = {media_id} WHERE slug = 'siteshield'")
        .update()
        .await?;

    let owner_id = owner.id as i64;
    let service_id = db::query!(
        "INSERT INTO services (user_id, product_id, status, billing_cycle, first_amount, recurring_amount)
         VALUES ({owner_id}, (SELECT id FROM products WHERE slug = 'siteshield'), 'pending', 'annually', 4900, 4900)
         RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("service id");
    let download = format!(
        "/client/services/{}/download",
        app::support::keys::service_key(service_id).await?
    );

    app.get(&download).acting_as(&owner).await.assert_not_found();

    db::query!("UPDATE services SET status = 'active' WHERE id = {service_id}")
        .update()
        .await?;
    let response = app.get(&download).acting_as(&owner).await;
    response.assert_ok();
    assert_eq!(response.text(), "PK\u{3}\u{4}theme");
    assert!(
        response
            .header("content-disposition")
            .is_some_and(|value| value.contains("theme.zip")),
        "downloads keep their original name"
    );

    app.get(&download).acting_as(&stranger).await.assert_not_found();

    app.get(format!(
        "/client/services/{}",
        app::support::keys::service_key(service_id).await?
    ))
    .acting_as(&owner)
    .await
    .assert_inertia()
    .equals("access.download", json!(download));

    Ok(())
}

#[laravel::test]
async fn files_in_use_need_confirmation_before_deleting(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    support::cart_with_plan(&app, "starter").await?;
    let admin = admin().await?;

    let file = app
        .post("/admin/media")
        .acting_as(&admin)
        .form([("private", "true")])
        .attach("file", Attachment::from_data(b"PK\x03\x04".to_vec(), "app.zip"))
        .await
        .json();
    let media_id = file["id"].as_i64().expect("media id");
    let path: Option<String> = db::query!("SELECT path FROM media WHERE id = {media_id}")
        .scalar()
        .await?;
    let path = path.expect("path");
    db::query!("UPDATE products SET download_media_id = {media_id} WHERE slug = 'siteshield'")
        .update()
        .await?;

    let usage = app
        .get(format!(
            "/admin/media-library/{}",
            app::support::keys::media_key(media_id).await?
        ))
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(usage["used"], json!(["download for SiteShield Security"]));

    app.delete(format!(
        "/admin/media/{}",
        app::support::keys::media_key(media_id).await?
    ))
    .acting_as(&admin)
    .from("/admin/media")
    .await
    .assert_redirect_to("/admin/media");
    disk.assert_exists(&path).await;

    app.delete(format!(
        "/admin/media/{}?force=true",
        app::support::keys::media_key(media_id).await?
    ))
    .acting_as(&admin)
    .from("/admin/media")
    .await
    .assert_redirect_to("/admin/media");
    disk.assert_missing(&path).await;
    app.assert_database_count("media", 0).await;
    let detached: Option<Option<i64>> = db::query!("SELECT download_media_id FROM products WHERE slug = 'siteshield'")
        .scalar()
        .await?;
    assert_eq!(detached, Some(None));

    Ok(())
}

#[laravel::test]
async fn branding_logos_join_the_media_library(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    app.seed(app::seeders::database).await;
    let admin = admin().await?;
    let fields = [
        ("company_name", "Nimbus"),
        ("show_name", "1"),
        ("primary_color", "#6420f5"),
        ("heading_font", "Manrope"),
        ("body_font", "DM Sans"),
        ("radius", "rounded"),
    ];

    app.post("/admin/branding")
        .acting_as(&admin)
        .form(fields)
        .attach("logo", Attachment::fake_image("logo.png", 120, 40))
        .await
        .assert_redirect_to("/admin/branding");
    let url: Option<String> = db::query!("SELECT url FROM media").scalar().await?;
    let url = url.expect("logo in library");
    app.get("/")
        .await
        .assert_inertia()
        .equals("branding.logo_url", json!(url));

    // Picking a library image for the favicon stores its URL as-is.
    app.post("/admin/branding")
        .acting_as(&admin)
        .form([fields.as_slice(), &[("picked_favicon", url.as_str())]].concat())
        .await
        .assert_redirect_to("/admin/branding");
    app.get("/")
        .await
        .assert_inertia()
        .equals("branding.favicon_url", json!(url));

    Ok(())
}
