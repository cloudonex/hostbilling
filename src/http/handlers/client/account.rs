use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::tax_ids;
use crate::http::middleware::{LOCALE_KEY, REFRESH_TRANSLATIONS};
use crate::models::User;
use crate::support::{i18n, settings};

pub async fn edit(Authenticated(user): Authenticated<User>) -> Page {
    let profile = json!({
        "name": user.name, "email": user.email, "company": user.company, "phone": user.phone,
        "address1": user.address1, "address2": user.address2, "city": user.city, "state": user.state,
        "postcode": user.postcode, "country": user.country, "locale": user.locale,
        "tax_id": user.tax_id, "tax_id_status": user.tax_id_status,
    });

    inertia::render("Client/Account", props! { profile })
}

#[laravel::input]
#[validate(authenticated)]
pub struct Profile {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(255))]
    pub company: Option<String>,
    #[validate(max_length(50))]
    pub phone: Option<String>,
    #[validate(max_length(255))]
    pub address1: Option<String>,
    #[validate(max_length(255))]
    pub address2: Option<String>,
    #[validate(max_length(120))]
    pub city: Option<String>,
    #[validate(max_length(120))]
    pub state: Option<String>,
    #[validate(max_length(30))]
    pub postcode: Option<String>,
    #[transform(uppercase)]
    #[validate(max_length(2))]
    pub country: Option<String>,
    /// A VAT number, GSTIN or other business tax number.
    #[validate(max_length(50))]
    pub tax_id: Option<String>,
    /// Empty follows the website's default language.
    #[validate(max_length(12))]
    pub locale: Option<String>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<Profile>,
) -> laravel::Result<Redirect> {
    let mut user = user;
    let settings = settings::get().await?;
    // Clients only choose a language while the website offers a choice; otherwise keep what they had.
    let locale = if user.is_admin() || settings.language_switcher {
        form.locale.filter(|code| !code.is_empty())
    } else {
        user.locale.clone()
    };
    if let Some(code) = &locale
        && (if user.is_admin() {
            !i18n::exists(code)
        } else {
            !settings.website_locales().contains(code)
        })
    {
        invalid!(locale => i18n::t("That language isn't available."));
    }
    let checked = tax_ids::for_client(Some(&user), form.tax_id.as_deref(), form.country.as_deref()).await?;

    update!(user {
        name: form.name,
        company: form.company,
        phone: form.phone,
        address1: form.address1,
        address2: form.address2,
        city: form.city,
        state: form.state,
        postcode: form.postcode,
        country: form.country,
        tax_id: checked.tax_id,
        tax_id_status: checked.status,
        locale: locale.clone(),
    })
    .await?;

    session.forget(LOCALE_KEY);
    session.put(REFRESH_TRANSLATIONS, true);
    i18n::set(&locale.unwrap_or_else(i18n::current));
    inertia::flash("success", i18n::t("Profile saved."))?;

    Ok(Redirect::to("/client/account"))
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

    Ok(Redirect::to("/client/account"))
}
