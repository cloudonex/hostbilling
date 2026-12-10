use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::session::Session;
use laravel::validation::invalid;

use crate::http::middleware::REFRESH_TRANSLATIONS;
use crate::support::{i18n, settings};

pub async fn edit() -> laravel::Result<Page> {
    let settings = settings::get().await?;
    let languages = i18n::languages();
    let localisation = serde_json::json!({
        "default_locale": settings.default_locale,
        "admin_locale": settings.admin_locale,
        "locales": settings.website_locales(),
        "language_switcher": settings.language_switcher,
        "detect_browser_language": settings.detect_browser_language,
    });

    Ok(inertia::render(
        "Admin/Localisation",
        props! { localisation, languages },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct LocalisationForm {
    #[validate(required, max_length(12))]
    pub default_locale: String,
    #[validate(required, max_length(12))]
    pub admin_locale: String,
    #[validate(max_items(50), each(max_length(12)))]
    pub locales: Vec<String>,
    pub language_switcher: bool,
    pub detect_browser_language: bool,
}

pub async fn update(session: Session, Valid(form): Valid<LocalisationForm>) -> laravel::Result<Redirect> {
    if !i18n::exists(&form.default_locale) {
        invalid!(default_locale => i18n::t("Choose an installed language."));
    }
    if !i18n::exists(&form.admin_locale) {
        invalid!(admin_locale => i18n::t("Choose an installed language."));
    }

    let mut settings = settings::get().await?;
    settings.default_locale = form.default_locale;
    settings.admin_locale = form.admin_locale;
    settings.locales = form.locales.into_iter().filter(|code| i18n::exists(code)).collect();
    settings.language_switcher = form.language_switcher;
    settings.detect_browser_language = form.detect_browser_language;
    settings.locales = settings.website_locales();
    settings::put(&settings).await?;
    session.put(REFRESH_TRANSLATIONS, true);

    inertia::flash("success", i18n::t("Language settings saved."))?;

    Ok(Redirect::to("/admin/settings/localisation"))
}
