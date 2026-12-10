use app::models::User;
use app::seeders;
use laravel::db;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

async fn admin() -> laravel::Result<User> {
    User::factory().admin().create().await
}

fn page(title: &str, slug: &str, blocks: serde_json::Value) -> serde_json::Value {
    json!({
        "title": title,
        "slug": slug,
        "seo_title": "",
        "meta_description": "",
        "published": true,
        "is_home": false,
        "show_in_header": true,
        "show_in_footer": false,
        "sort": 5,
        "blocks": blocks,
    })
}

#[laravel::test]
async fn pages_are_served_from_the_site_root(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.get("/about")
        .await
        .assert_inertia()
        .component("Site/Page")
        .equals("page.title", "About us")
        .equals("page.blocks.0.type", "rich_text");
    app.get("/p/about").await.assert_redirect_to("/about");
    app.get("/home").await.assert_redirect_to("/");
    app.get("/no-such-page").await.assert_not_found();
    app.get("/about/nested").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_home_page_is_built_from_blocks(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.get("/")
        .await
        .assert_inertia()
        .component("Site/Page")
        .equals("page.blocks.0.type", "hero")
        .has("context.groups")
        .has("context.products");

    Ok(())
}

#[laravel::test]
async fn admins_build_pages_and_unsafe_markup_is_removed(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let blocks = json!([
        { "id": "a", "type": "rich_text", "data": { "html": "<h2>Plans</h2><p onclick=\"steal()\">Fast<script>alert(1)</script></p>", "width": "narrow" } },
        { "id": "b", "type": "cta", "data": { "heading": "Go", "button_label": "Buy", "button_url": "javascript:alert(1)" } },
    ]);

    app.post("/admin/pages")
        .acting_as(&admin)
        .json(page("Why us", "", blocks))
        .await
        .assert_redirect_contains("/admin/pages/");

    let stored: serde_json::Value = db::query!("SELECT blocks FROM pages WHERE slug = 'why-us'")
        .scalar()
        .await?
        .expect("page");
    assert_eq!(stored[0]["data"]["html"], "<h2>Plans</h2><p>Fast</p>");
    assert_eq!(stored[1]["data"]["button_url"], "");

    app.get("/why-us").await.assert_inertia().equals("page.title", "Why us");
    app.get("/")
        .await
        .assert_inertia()
        .equals("nav.header.1.url", "/why-us")
        .equals("nav.header.1.label", "Why us");

    Ok(())
}

#[laravel::test]
async fn pages_cannot_take_reserved_or_used_urls(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let admin = admin().await?;

    for slug in ["cart", "admin", "about"] {
        app.post("/admin/pages")
            .acting_as(&admin)
            .from("/admin/pages/create")
            .json(page("Clash", slug, json!([])))
            .await
            .assert_invalid(&["slug"]);
    }

    app.post("/admin/pages")
        .acting_as(&admin)
        .from("/admin/pages/create")
        .json(page("Clash", "", json!([{ "id": "x", "type": "iframe", "data": {} }])))
        .await
        .assert_invalid(&["blocks"]);

    Ok(())
}

#[laravel::test]
async fn a_new_home_page_replaces_the_old_one(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let admin = admin().await?;
    let mut landing = page(
        "Landing",
        "landing",
        json!([{ "id": "h", "type": "hero", "data": { "heading": "Black Friday" } }]),
    );
    landing["is_home"] = json!(true);

    app.post("/admin/pages")
        .acting_as(&admin)
        .json(landing)
        .await
        .assert_redirect();

    let homes: Option<i64> = db::query!("SELECT count(*) FROM pages WHERE is_home").scalar().await?;
    assert_eq!(homes, Some(1));
    app.get("/")
        .await
        .assert_inertia()
        .equals("page.blocks.0.data.heading", "Black Friday");

    Ok(())
}

#[laravel::test]
async fn announcements_are_written_in_markdown_and_shown_safely(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.post("/admin/announcements")
        .acting_as(&admin)
        .json(json!({
            "title": "Maintenance",
            "body": "**Tonight** at 2am.\n\n<img src=x onerror=alert(1)> [docs](javascript:alert(1))",
            "published": true,
        }))
        .await
        .assert_redirect_to("/admin/announcements");

    let slug: String = db::query!("SELECT slug FROM announcements WHERE title = 'Maintenance'")
        .scalar()
        .await?
        .expect("announcement");
    app.get(format!("/announcements/{slug}")).await.assert_inertia().equals(
        "announcement.body",
        "<p><strong>Tonight</strong> at 2am.</p>\n<p><img src=\"x\"> <a rel=\"noopener noreferrer\">docs</a></p>\n",
    );
    app.get("/announcements")
        .await
        .assert_inertia()
        .equals("announcements.0.excerpt", "Tonight at 2am. docs");

    Ok(())
}

#[laravel::test]
async fn page_text_blocks_are_written_in_markdown(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let blocks = json!([
        { "id": "a", "type": "rich_text", "data": { "markdown": "# Plans\n\n| Plan | Price |\n| --- | --- |\n| Basic | $1 |" } },
    ]);

    app.post("/admin/pages")
        .acting_as(&admin)
        .json(page("Compare", "compare", blocks))
        .await
        .assert_redirect_contains("/admin/pages/");

    let response = app.get("/compare").await;
    let page = response.assert_inertia();
    page.equals(
        "page.blocks.0.data.markdown",
        "# Plans\n\n| Plan | Price |\n| --- | --- |\n| Basic | $1 |",
    );
    let html: serde_json::Value = db::query!("SELECT blocks FROM pages WHERE slug = 'compare'")
        .scalar()
        .await?
        .expect("page");
    let html = html[0]["data"]["html"].as_str().unwrap_or_default().to_owned();
    assert!(
        html.starts_with("<h2>Plans</h2>") && html.contains("<td>Basic</td>"),
        "{html}"
    );

    Ok(())
}

#[laravel::test]
async fn the_content_admin_is_hidden_from_clients(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;

    app.get("/admin/pages").acting_as(&client).await.assert_not_found();
    app.post("/admin/media")
        .acting_as(&client)
        .attach("file", Attachment::fake_image("x.png", 10, 10))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn editors_upload_images_for_their_pages(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = admin().await?;

    let response = app
        .post("/admin/media")
        .acting_as(&admin)
        .attach("file", Attachment::fake_image("team.png", 640, 480))
        .await;
    let url = response.assert_ok().json()["url"].as_str().expect("url").to_owned();

    disk.assert_exists(url.trim_start_matches("/storage/")).await;
    app.assert_database_has("media", json!({ "url": url, "name": "team.png" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn branding_sets_the_logo_and_theme(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    app.seed(seeders::database).await;
    let admin = admin().await?;

    app.post("/admin/branding")
        .acting_as(&admin)
        .form([
            ("company_name", "Nimbus Hosting"),
            ("show_name", "0"),
            ("primary_color", "#0EA5E9"),
            ("heading_font", "Manrope"),
            ("body_font", "DM Sans"),
            ("radius", "pill"),
            ("tagline", "Hosting with a silver lining."),
            ("announcement_text", "Spring sale"),
            ("announcement_url", "/hosting/shared-hosting"),
            ("socials[x]", "https://x.com/nimbus"),
            ("socials[facebook]", ""),
        ])
        .attach("logo", Attachment::fake_image("logo.png", 300, 80))
        .await
        .assert_redirect_to("/admin/branding");

    let branding = app.get("/").await.assert_inertia();
    let logo = branding
        .prop("branding.logo_url")
        .and_then(|url| url.as_str())
        .expect("logo url")
        .to_owned();
    disk.assert_exists(logo.trim_start_matches("/storage/")).await;
    branding
        .equals("app.name", "Nimbus Hosting")
        .equals("branding.show_name", false)
        .equals("branding.palette.600", "#0ea5e9")
        .equals("branding.radius", "pill")
        .equals("branding.socials.x", "https://x.com/nimbus");

    app.get("/about")
        .await
        .assert_see("--color-brand-600:#0ea5e9")
        .assert_see("family=dm-sans");

    Ok(())
}

#[laravel::test]
async fn branding_rejects_bad_colours_and_scripts(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let base = [
        ("company_name", "Nimbus"),
        ("show_name", "1"),
        ("heading_font", "Inter"),
        ("body_font", "Inter"),
        ("radius", "rounded"),
    ];

    app.post("/admin/branding")
        .acting_as(&admin)
        .from("/admin/branding")
        .form([base.as_slice(), &[("primary_color", "red")]].concat())
        .await
        .assert_redirect_back_with_errors(&["primary_color"]);

    app.post("/admin/branding")
        .acting_as(&admin)
        .from("/admin/branding")
        .form(
            [
                base.as_slice(),
                &[
                    ("primary_color", "#000000"),
                    ("announcement_url", "javascript:alert(1)"),
                ],
            ]
            .concat(),
        )
        .await
        .assert_redirect_back_with_errors(&["announcement_url"]);

    app.post("/admin/branding")
        .acting_as(&admin)
        .from("/admin/branding")
        .form([base.as_slice(), &[("primary_color", "#000000")]].concat())
        .attach("logo", Attachment::fake("logo.svg", 2))
        .await
        .assert_redirect_back_with_errors(&["logo"]);

    Ok(())
}

#[laravel::test]
async fn the_branding_screen_opens(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.get("/admin/branding")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Branding")
        .has("saved")
        .has("branding.css");

    Ok(())
}

#[laravel::test]
async fn product_and_group_descriptions_show_on_the_store(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    db::query!("UPDATE products SET description = '**Great** for blogs.' WHERE slug = 'starter'")
        .update()
        .await?;
    db::query!("UPDATE product_groups SET description = 'All plans include *free SSL*.' WHERE slug = 'shared-hosting'")
        .update()
        .await?;

    app.get("/hosting/shared-hosting")
        .await
        .assert_inertia()
        .equals("description", "<p>All plans include <em>free SSL</em>.</p>\n")
        .equals("products.0.description", "<p><strong>Great</strong> for blogs.</p>\n");

    Ok(())
}
