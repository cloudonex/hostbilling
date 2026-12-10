use app::actions::invoices::{self, NewItem};
use app::mail::Notice;
use app::models::User;
use app::seeders;
use app::support::i18n;
use app::support::settings;
use laravel::db;
use laravel::mail;
use laravel::model::update;
use laravel::testing::prelude::*;

async fn languages(switcher: bool, default: &str, offered: &[&str]) -> laravel::Result<()> {
    let mut current = settings::get().await?;
    current.language_switcher = switcher;
    current.default_locale = default.into();
    current.locales = offered.iter().map(|code| (*code).to_owned()).collect();
    settings::put(&current).await
}

#[laravel::test]
async fn one_global_language_applies_to_everyone(app: Application) -> laravel::Result<()> {
    languages(false, "es", &["es", "fr"]).await?;
    let client = User::factory().create().await?;
    let mut chosen = client.clone();
    update!(chosen { locale: Some("fr") }).await?;

    app.get("/")
        .header("accept-language", "fr")
        .await
        .assert_inertia()
        .equals("locale.current", "es")
        .equals("locale.switcher", false)
        .equals("translations.locale", "es");
    app.get("/client/account")
        .acting_as(&chosen)
        .await
        .assert_inertia()
        .equals("locale.current", "es");

    // Without a switcher there is nothing to choose.
    app.put("/locale")
        .from("/")
        .form([("locale", "fr")])
        .await
        .assert_redirect_back_with_errors(&["locale"]);

    Ok(())
}

#[laravel::test]
async fn visitors_switch_between_offered_languages(app: Application) -> laravel::Result<()> {
    languages(true, "en", &["en", "fr", "es"]).await?;

    app.get("/")
        .header("accept-language", "fr-CA,fr;q=0.9")
        .await
        .assert_inertia()
        .equals("locale.current", "fr")
        .equals(
            "locale.languages",
            json!([
                { "code": "en", "name": "English" },
                { "code": "fr", "name": "Français" },
                { "code": "es", "name": "Español" },
            ]),
        );

    app.put("/locale")
        .from("/")
        .form([("locale", "es")])
        .await
        .assert_redirect_to("/")
        .assert_session_has("locale", "es");
    app.get("/")
        .with_session(json!({ "locale": "es" }))
        .header("accept-language", "fr")
        .await
        .assert_inertia()
        .equals("locale.current", "es")
        .equals("translations.locale", "es");

    // Installed but not offered.
    app.put("/locale")
        .from("/")
        .form([("locale", "de")])
        .await
        .assert_redirect_back_with_errors(&["locale"]);

    Ok(())
}

#[laravel::test]
async fn clients_keep_their_language_on_their_account(app: Application) -> laravel::Result<()> {
    languages(true, "en", &["en", "de"]).await?;
    let client = User::factory().create().await?;

    app.put("/client/account")
        .acting_as(&client)
        .form([("name", "Ana"), ("locale", "de")])
        .await
        .assert_redirect_to("/client/account");
    let saved = User::find(client.id).await?.expect("client");
    assert_eq!(saved.locale.as_deref(), Some("de"));

    app.get("/client")
        .acting_as(&saved)
        .await
        .assert_inertia()
        .equals("locale.current", "de")
        .equals("translations.locale", "de");

    app.put("/client/account")
        .acting_as(&saved)
        .from("/client/account")
        .form([("name", "Ana"), ("locale", "bn")])
        .await
        .assert_redirect_back_with_errors(&["locale"]);

    // Turning the switcher off puts everyone back on the default, without losing the choice.
    languages(false, "en", &["en", "de"]).await?;
    app.get("/client")
        .acting_as(&saved)
        .await
        .assert_inertia()
        .equals("locale.current", "en");
    app.put("/client/account")
        .acting_as(&saved)
        .form([("name", "Ana"), ("locale", "")])
        .await
        .assert_redirect_to("/client/account");
    assert_eq!(
        User::find(client.id).await?.expect("client").locale.as_deref(),
        Some("de")
    );

    Ok(())
}

#[laravel::test]
async fn staff_use_the_admin_language_or_their_own(app: Application) -> laravel::Result<()> {
    languages(false, "en", &["en"]).await?;
    let admin = User::factory().admin().create().await?;

    app.put("/admin/settings/localisation")
        .acting_as(&admin)
        .json(json!({
            "default_locale": "en",
            "admin_locale": "pt",
            "locales": ["en", "es", "xx"],
            "language_switcher": true,
            "detect_browser_language": false,
        }))
        .await
        .assert_redirect_to("/admin/settings/localisation");
    let saved = settings::get().await?;
    assert_eq!(saved.admin_locale, "pt");
    assert_eq!(saved.locales, vec!["en", "es"], "unknown languages are dropped");

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("locale.current", "pt");
    // Staff may pick any installed language for themselves, even one the website doesn't offer.
    app.put("/locale")
        .acting_as(&admin)
        .from("/admin")
        .form([("locale", "bn")])
        .await
        .assert_redirect_to("/admin");
    let admin = User::find(admin.id).await?.expect("admin");
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("locale.current", "bn");

    app.put("/admin/settings/localisation")
        .acting_as(&admin)
        .json(json!({
            "default_locale": "zz",
            "admin_locale": "en",
            "locales": [],
            "language_switcher": false,
            "detect_browser_language": false,
        }))
        .await
        .assert_invalid(&["default_locale"]);

    Ok(())
}

#[laravel::test]
async fn emails_go_out_in_the_recipients_language(_app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    languages(true, "en", &["en", "de"]).await?;
    let german = User::factory().create().await?;
    let mut chosen = german.clone();
    update!(chosen { locale: Some("de") }).await?;
    let english = User::factory().create().await?;

    for user in [&german, &english] {
        let invoice = invoices::create(user.id as i64, vec![NewItem::manual("Setup", 1000)], None, None).await?;
        invoices::notify_created(&invoice).await?;
    }

    let subjects: Vec<(String, String)> = mail
        .queued::<Notice>()
        .iter()
        .map(|email| {
            (
                email.mailable().subject.clone(),
                email
                    .mailable()
                    .lines
                    .iter()
                    .map(|line| line.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" "),
            )
        })
        .collect();
    let key = "A new invoice has been generated for your account.";
    let translated = i18n::translate("de", key);
    assert_ne!(translated, key, "German translation missing");
    assert!(
        subjects.iter().any(|(_, body)| body.contains(&translated)),
        "{subjects:?}"
    );
    assert!(subjects.iter().any(|(_, body)| body.contains(key)), "{subjects:?}");

    Ok(())
}

#[laravel::test]
async fn visitors_see_content_in_their_language(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    languages(true, "en", &["en", "es", "ar"]).await?;
    let admin = User::factory().admin().create().await?;

    app.post("/admin/pages")
        .acting_as(&admin)
        .json(json!({
            "title": "Pricing",
            "slug": "pricing",
            "seo_title": "",
            "meta_description": "",
            "published": true,
            "is_home": false,
            "show_in_header": true,
            "show_in_footer": false,
            "sort": 5,
            "blocks": [{ "id": "a", "type": "rich_text", "data": { "html": "<p>Plans</p>" } }],
            "translations": {
                "es": {
                    "title": "Precios",
                    "blocks": [{ "id": "a", "type": "rich_text", "data": { "html": "<p>Planes<script>x()</script></p>" } }],
                },
                "ar": { "title": "الأسعار", "blocks": [] },
                "xx": { "title": "Unknown" },
            },
        }))
        .await
        .assert_redirect_contains("/admin/pages/");
    let stored: serde_json::Value = db::query!("SELECT translations FROM pages WHERE slug = 'pricing'")
        .scalar()
        .await?
        .expect("page");
    assert_eq!(stored["es"]["blocks"][0]["data"]["html"], "<p>Planes</p>");
    assert!(stored.get("xx").is_none());

    db::query!(
        "UPDATE products SET translations = '{{\"es\": {{\"name\": \"Inicial\", \"features\": [\"Rápido\"]}}}}'
         WHERE slug = 'starter'"
    )
    .update()
    .await?;

    let spanish = json!({ "locale": "es" });
    app.get("/pricing")
        .with_session(spanish.clone())
        .await
        .assert_inertia()
        .equals("page.title", "Precios")
        .equals("page.blocks.0.data.html", "<p>Planes</p>")
        .equals("nav.header.0.title", "Precios");
    app.get("/hosting/shared-hosting")
        .with_session(spanish)
        .await
        .assert_inertia()
        .equals("products.0.name", "Inicial")
        .equals("products.0.features", json!(["Rápido"]));

    // Arabic has a title but no blocks of its own, so the default blocks show, laid out right to left.
    app.get("/pricing")
        .with_session(json!({ "locale": "ar" }))
        .await
        .assert_inertia()
        .equals("locale.dir", "rtl")
        .equals("page.title", "الأسعار")
        .equals("page.blocks.0.data.html", "<p>Plans</p>");
    app.get("/pricing")
        .await
        .assert_inertia()
        .equals("locale.dir", "ltr")
        .equals("page.title", "Pricing");

    // Staff always edit the default text.
    app.get("/admin/products")
        .acting_as(&admin)
        .with_session(json!({ "locale": "es" }))
        .await
        .assert_inertia()
        .has("content_languages");
    let id: i64 = db::query!("SELECT id FROM products WHERE slug = 'starter'")
        .scalar()
        .await?
        .expect("product");
    app.get(format!("/admin/products/{id}/edit"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("product.name", "Starter")
        .equals("product.translations.es.name", "Inicial");

    Ok(())
}
