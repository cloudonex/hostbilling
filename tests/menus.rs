use app::models::User;
use app::seeders;
use app::support::settings;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn admin() -> laravel::Result<User> {
    User::factory().admin().create().await
}

async fn id(sql_slug: &str, table: &str) -> laravel::Result<i64> {
    let id: Option<i64> = match table {
        "pages" => {
            db::query!("SELECT id FROM pages WHERE slug = {sql_slug}")
                .scalar()
                .await?
        }
        _ => {
            db::query!("SELECT id FROM product_groups WHERE slug = {sql_slug}")
                .scalar()
                .await?
        }
    };

    Ok(id.expect("seeded record"))
}

#[laravel::test]
async fn the_site_keeps_its_menus_until_they_are_edited(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let response = app.get("/").await;
    let page = response.assert_inertia();
    page.equals("nav.header.0.url", "/hosting/shared-hosting")
        .equals("nav.footer.0.label", "Hosting")
        .equals("nav.footer.0.url", Value::Null)
        .equals("nav.footer.1.label", "Company");

    Ok(())
}

#[laravel::test]
async fn admins_build_menus_with_submenus_and_custom_links(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let admin = admin().await?;
    let about = id("about", "pages").await?;
    let vps = id("vps-hosting", "groups").await?;

    app.put("/admin/menus")
        .acting_as(&admin)
        .json(json!({
            "header": [
                {
                    "id": "products",
                    "kind": "heading",
                    "label": "Products",
                    "labels": { "es": "Productos", "xx": "ignored" },
                    "children": [
                        { "id": "vps", "kind": "group", "group_id": vps },
                        { "id": "status", "kind": "link", "label": "Status", "url": "https://status.example.com", "new_tab": true,
                          "children": [{ "id": "too-deep", "kind": "link", "label": "Deep", "url": "/deep" }] },
                    ],
                },
                { "id": "about", "kind": "page", "page_id": about, "label": "  " },
                { "id": "empty", "kind": "heading", "label": "Nothing under me" },
            ],
            "footer": [
                { "id": "help", "kind": "link", "label": "Help", "url": "/help" },
            ],
        }))
        .await
        .assert_redirect_to("/admin/menus");

    let saved: Value = db::query!("SELECT items FROM menus WHERE location = 'header'")
        .scalar()
        .await?
        .expect("header menu");
    assert_eq!(saved[0]["labels"], json!({ "es": "Productos" }));
    assert!(
        saved[0]["children"][1].get("children").is_none(),
        "submenus are one level deep"
    );

    let response = app.get("/").await;
    let page = response.assert_inertia();
    page.equals(
        "nav.header",
        json!([
            {
                "label": "Products",
                "url": null,
                "new_tab": false,
                "children": [
                    { "label": "VPS Hosting", "url": "/hosting/vps-hosting", "new_tab": false, "children": [] },
                    { "label": "Status", "url": "https://status.example.com", "new_tab": true, "children": [] },
                ],
            },
            { "label": "About us", "url": "/about", "new_tab": false, "children": [] },
        ]),
    )
    .equals("nav.footer.0.label", "Help");

    let mut current = settings::get().await?;
    current.language_switcher = true;
    current.locales = vec!["en".into(), "es".into()];
    settings::put(&current).await?;
    app.get("/")
        .with_session(json!({ "locale": "es" }))
        .await
        .assert_inertia()
        .equals("nav.header.0.label", "Productos");

    // An unpublished page drops out of the menu rather than linking to a 404.
    db::query!("UPDATE pages SET published = FALSE WHERE id = {about}")
        .update()
        .await?;
    app.get("/").await.assert_inertia().has_count("nav.header", 1);

    Ok(())
}

#[laravel::test]
async fn unsafe_or_incomplete_items_are_refused(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let save = |header: Value| {
        app.put("/admin/menus")
            .acting_as(&admin)
            .from("/admin/menus")
            .json(json!({ "header": header, "footer": [] }))
    };

    save(json!([{ "id": "x", "kind": "link", "label": "Evil", "url": "javascript:alert(1)" }]))
        .await
        .assert_invalid(&["items"]);
    save(json!([{ "id": "x", "kind": "link", "url": "/pricing" }]))
        .await
        .assert_invalid(&["items"]);
    save(json!([{ "id": "x", "kind": "page" }]))
        .await
        .assert_invalid(&["items"]);
    save(json!([{ "id": "x", "kind": "heading", "label": "Top", "children": [{ "id": "y", "kind": "heading", "label": "Nested" }] }]))
        .await
        .assert_invalid(&["items"]);

    Ok(())
}

#[laravel::test]
async fn clients_cannot_edit_menus(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;

    app.get("/admin/menus").acting_as(&client).await.assert_not_found();
    app.put("/admin/menus")
        .acting_as(&client)
        .json(json!({ "header": [], "footer": [] }))
        .await
        .assert_not_found();

    Ok(())
}
