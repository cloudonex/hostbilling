mod handle_inertia_requests;

use laravel::auth::Authenticated;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::session::Session;

pub use handle_inertia_requests::{HandleInertiaRequests, REFRESH_TRANSLATIONS};

use crate::actions::affiliates;
use crate::models::User;
use crate::support::{i18n, settings};

pub const AFFILIATE_KEY: &str = "affiliate_id";

#[middleware]
pub async fn require_admin(
    Authenticated(user): Authenticated<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !user.is_admin() {
        return Err(laravel::abort(404));
    }

    Ok(next.run(request).await)
}

/// Remembers the affiliate from a `?ref=CODE` link for the rest of the visit.
#[middleware]
pub async fn track_affiliate(session: Session, request: Request, next: Next) -> laravel::Result<Response> {
    let code = request
        .uri()
        .query()
        .and_then(|query| query.split('&').find_map(|pair| pair.strip_prefix("ref=")))
        .map(str::to_owned);

    if let Some(code) = code
        && session.get::<i64>(AFFILIATE_KEY).is_none()
        && let Some(affiliate_id) = affiliates::find_by_code(&code).await?
    {
        session.put(AFFILIATE_KEY, affiliate_id);
        affiliates::count_visit(affiliate_id).await?;
    }

    Ok(next.run(request).await)
}

/// Chooses the language for the request: staff use their own or the admin panel's; everyone else gets
/// the website default unless the switcher is on and they (or their browser) chose another.
#[middleware]
pub async fn set_locale(request: Request, next: Next) -> laravel::Result<Response> {
    let settings = settings::get().await?;
    let user: Option<User> = request.user().await?;
    let chosen = |code: &Option<String>| code.clone().filter(|code| i18n::exists(code));

    let locale = match &user {
        Some(user) if user.is_admin() => chosen(&user.locale).unwrap_or_else(|| {
            if request.uri().path().starts_with("/admin") {
                settings.admin_locale.clone()
            } else {
                settings.default_locale.clone()
            }
        }),
        _ if !settings.language_switcher => settings.default_locale.clone(),
        _ => {
            let offered = settings.website_locales();
            let offered_only = |code: Option<String>| code.filter(|code| offered.contains(code));
            let session: Option<String> = request.session()?.get(LOCALE_KEY);

            offered_only(user.as_ref().and_then(|user| user.locale.clone()))
                .or_else(|| offered_only(session))
                .or_else(|| {
                    settings
                        .detect_browser_language
                        .then(|| request.header("accept-language"))
                        .flatten()
                        .and_then(|header| i18n::negotiate(header, &offered))
                })
                .unwrap_or_else(|| settings.default_locale.clone())
        }
    };

    i18n::set(if i18n::exists(&locale) { &locale } else { i18n::FALLBACK });

    Ok(next.run(request).await)
}

pub const LOCALE_KEY: &str = "locale";
