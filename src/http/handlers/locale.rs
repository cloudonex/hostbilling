use laravel::auth::Auth;
use laravel::model::update;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::validation::invalid;

use crate::http::middleware::{LOCALE_KEY, REFRESH_TRANSLATIONS};
use crate::models::User;
use crate::support::{i18n, settings};

#[laravel::input]
#[validate(anyone)]
pub struct ChooseLocale {
    #[validate(required, max_length(12))]
    pub locale: String,
}

/// The language switcher: remembers the choice for the visit and, for signed-in users, on their account.
pub async fn update(auth: Auth<User>, session: Session, Valid(form): Valid<ChooseLocale>) -> laravel::Result<Redirect> {
    let user = auth.user().await?;
    let staff = user.as_ref().is_some_and(User::is_admin);
    let settings = settings::get().await?;
    let allowed = if staff {
        i18n::exists(&form.locale)
    } else {
        settings.language_switcher && settings.website_locales().contains(&form.locale)
    };

    if !allowed {
        invalid!(locale => "That language isn't available.");
    }

    session.put(LOCALE_KEY, form.locale.clone());
    session.put(REFRESH_TRANSLATIONS, true);
    if let Some(mut user) = user {
        update!(user {
            locale: Some(form.locale.clone())
        })
        .await?;
    }

    Ok(Redirect::back())
}
