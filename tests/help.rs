use app::models::User;
use laravel::db;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

/// Builds Getting started › Accounts through the admin pages and returns the section's key.
async fn section(app: &Application, admin: &User) -> laravel::Result<Uuid> {
    app.post("/admin/help-categories")
        .acting_as(admin)
        .json(json!({ "name": "Getting started", "description": "First steps", "icon": "rocket" }))
        .await
        .assert_redirect();
    let category: Option<Uuid> = db::query!("SELECT uuid FROM help_categories WHERE slug = 'getting-started'")
        .scalar()
        .await?;
    app.post("/admin/help-sections")
        .acting_as(admin)
        .json(json!({ "category": category.expect("category"), "name": "Accounts" }))
        .await
        .assert_redirect();
    let section: Option<Uuid> = db::query!("SELECT uuid FROM help_sections WHERE name = 'Accounts'")
        .scalar()
        .await?;

    Ok(section.expect("section"))
}

async fn write(app: &Application, admin: &User, section: Uuid, article: serde_json::Value) -> laravel::Result<String> {
    let mut body = json!({
        "section": section,
        "body": "## Before you start\n\nOpen the **client area**.\n\n## Steps\n\nChoose *Profile & security*.",
        "published": true,
        "promoted": false,
        "clients_only": false,
    });
    body.as_object_mut()
        .expect("object")
        .extend(article.as_object().expect("object").clone());
    let title = body["title"].as_str().expect("title").to_owned();
    app.post("/admin/help-articles")
        .acting_as(admin)
        .json(body)
        .await
        .assert_redirect();
    let slug: Option<String> = db::query!("SELECT slug FROM help_articles WHERE title = {title}")
        .scalar()
        .await?;

    Ok(slug.expect("article"))
}

#[laravel::test]
async fn visitors_browse_and_search_published_articles(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let section = section(&app, &admin).await?;
    let slug = write(
        &app,
        &admin,
        section,
        json!({ "title": "Reset your password", "promoted": true }),
    )
    .await?;
    assert_eq!(slug, "reset-your-password");
    let draft = write(
        &app,
        &admin,
        section,
        json!({ "title": "Password rules", "published": false }),
    )
    .await?;

    app.get("/help")
        .await
        .assert_inertia()
        .has_count("categories", 1)
        .equals("categories.0.articles", 1)
        .equals("promoted.0.slug", &slug);
    app.get("/help/categories/getting-started")
        .await
        .assert_inertia()
        .equals("sections.0.name", "Accounts")
        .has_count("sections.0.articles", 1);
    app.get(format!("/help/articles/{slug}"))
        .await
        .assert_inertia()
        .equals("trail.category", "Getting started")
        .satisfies("article.body", |body: String| {
            body.contains("<h2>Before you start</h2>")
        });

    // Search matches the start of words while someone is still typing, and leaves drafts out.
    app.get("/help/search?q=passw")
        .await
        .assert_inertia()
        .has_count("results", 1)
        .equals("results.0.slug", &slug);
    app.get("/help/suggestions?q=client%20are")
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.title", "Reset your password");

    // A question written as a sentence still finds the article through its longer words.
    app.get("/help/suggestions?q=How%20do%20I%20reset%20my%20login%20password")
        .await
        .assert_json_path("0.slug", &slug);

    // Drafts are hidden from visitors; staff who write articles can preview them.
    app.get(format!("/help/articles/{draft}")).await.assert_not_found();
    app.get(format!("/help/articles/{draft}"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("article.published", false);

    Ok(())
}

#[laravel::test]
async fn client_only_articles_need_a_sign_in(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;
    let section = section(&app, &admin).await?;
    let slug = write(
        &app,
        &admin,
        section,
        json!({ "title": "Your nameservers", "clients_only": true }),
    )
    .await?;

    app.get(format!("/help/articles/{slug}")).await.assert_not_found();
    app.get("/help/search?q=nameservers")
        .await
        .assert_inertia()
        .has_count("results", 0);
    app.get(format!("/help/articles/{slug}"))
        .acting_as(&client)
        .await
        .assert_inertia()
        .equals("article.clients_only", true);
    app.get("/help/search?q=nameservers")
        .acting_as(&client)
        .await
        .assert_inertia()
        .has_count("results", 1);

    Ok(())
}

#[laravel::test]
async fn each_reader_has_one_vote(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;
    let other = User::factory().create().await?;
    let section = section(&app, &admin).await?;
    let slug = write(&app, &admin, section, json!({ "title": "Add an email account" })).await?;
    let votes = format!("/help/articles/{slug}/votes");

    app.post(&votes)
        .acting_as(&client)
        .json(json!({ "helpful": true }))
        .await
        .assert_redirect();
    app.post(&votes)
        .acting_as(&client)
        .json(json!({ "helpful": true }))
        .await
        .assert_redirect();
    app.assert_database_has("help_articles", json!({ "slug": slug, "helpful": 1, "not_helpful": 0 }))
        .await;

    // Changing your mind moves the vote rather than adding one.
    app.post(&votes)
        .acting_as(&client)
        .json(json!({ "helpful": false }))
        .await
        .assert_redirect();
    app.post(&votes)
        .acting_as(&other)
        .json(json!({ "helpful": true }))
        .await
        .assert_redirect();
    app.assert_database_has("help_articles", json!({ "slug": slug, "helpful": 1, "not_helpful": 1 }))
        .await;
    app.get(format!("/help/articles/{slug}"))
        .acting_as(&client)
        .await
        .assert_inertia()
        .equals("vote", false);

    Ok(())
}

#[laravel::test]
async fn translated_articles_are_found_in_either_language(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let section = section(&app, &admin).await?;
    let slug = write(
        &app,
        &admin,
        section,
        json!({
            "title": "Point your domain",
            "translations": { "es": { "title": "Apuntar su dominio", "body": "Cambie los servidores DNS." } },
        }),
    )
    .await?;

    app.get("/help/search?q=apuntar")
        .await
        .assert_inertia()
        .equals("results.0.slug", &slug);
    app.get("/help/search?q=servidores")
        .await
        .assert_inertia()
        .has_count("results", 1);

    Ok(())
}

#[laravel::test]
async fn structure_in_use_is_kept_and_writers_need_the_permission(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let section = section(&app, &admin).await?;
    write(&app, &admin, section, json!({ "title": "Log in" })).await?;
    let category: Option<Uuid> = db::query!("SELECT uuid FROM help_categories").scalar().await?;
    let category = category.expect("category");

    app.delete(format!("/admin/help-sections/{section}"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/help-categories/{category}"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.assert_database_has("help_sections", json!({ "uuid": section }))
        .await;
    app.assert_database_has("help_categories", json!({ "uuid": category }))
        .await;

    // A slug typed by hand that is taken is refused rather than changed.
    app.post("/admin/help-articles")
        .acting_as(&admin)
        .json(json!({
            "title": "Signing in", "slug": "log-in", "section": section,
            "published": true, "promoted": false, "clients_only": false,
        }))
        .await
        .assert_invalid(&["slug"]);

    let support: Option<i64> = db::query!("SELECT id FROM roles WHERE name = 'Support'")
        .scalar()
        .await?;
    let writer = User::factory().staff(support.expect("role")).create().await?;
    let readers: Option<i64> =
        db::query!("INSERT INTO roles (name, permissions) VALUES ('Readers', '[\"tickets.view\"]') RETURNING id")
            .scalar()
            .await?;
    let reader = User::factory().staff(readers.expect("role")).create().await?;
    app.get("/admin/help-articles").acting_as(&writer).await.assert_ok();
    app.get("/admin/help-articles")
        .acting_as(&reader)
        .await
        .assert_forbidden();
    app.post("/admin/help-sections")
        .acting_as(&reader)
        .json(json!({ "category": category, "name": "Billing" }))
        .await
        .assert_forbidden();

    Ok(())
}
