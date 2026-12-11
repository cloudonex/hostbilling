//! A staff member's own profile: name, the admin's language and password.

use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::validation::invalid;
use serde_json::json;

use crate::http::middleware::{LOCALE_KEY, REFRESH_TRANSLATIONS};
use crate::models::User;
use crate::support::i18n;

pub async fn edit(Authenticated(user): Authenticated<User>) -> Page {
    let profile = json!({ "name": user.name, "email": user.email, "locale": user.locale });

    inertia::render("Admin/Profile", props! { profile })
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileForm {
    #[validate(required, max_length(255))]
    pub name: String,
    /// Empty follows the website's default language.
    #[validate(max_length(12))]
    pub locale: Option<String>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<ProfileForm>,
) -> laravel::Result<Redirect> {
    let mut user = user;
    let locale = form.locale.filter(|code| !code.is_empty());
    if let Some(code) = &locale
        && !i18n::exists(code)
    {
        invalid!(locale => i18n::t("That language isn't available."));
    }

    update!(user {
        name: form.name,
        locale: locale.clone()
    })
    .await?;

    session.forget(LOCALE_KEY);
    session.put(REFRESH_TRANSLATIONS, true);
    i18n::set(&locale.unwrap_or_else(i18n::current));
    inertia::flash("success", i18n::t("Profile saved."))?;

    Ok(Redirect::to("/admin/profile"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChangePassword {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, min_length(8), confirmed)]
    pub password: Password,
}

pub async fn password(auth: Auth<User>, Valid(form): Valid<ChangePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    inertia::flash("success", i18n::t("Password changed. Other devices were signed out."))?;

    Ok(Redirect::to("/admin/profile"))
}
