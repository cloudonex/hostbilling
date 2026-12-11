mod demo;
mod handle_inertia_requests;

use laravel::auth::Authenticated;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::session::Session;

pub use demo::demo_guard;
pub use handle_inertia_requests::{HandleInertiaRequests, REFRESH_TRANSLATIONS};

use crate::actions::affiliates;
use crate::http::handlers::impersonation;
use crate::models::User;
use crate::support::{audit, features, i18n, permissions, settings};

pub const AFFILIATE_KEY: &str = "affiliate_id";

#[middleware]
pub async fn require_admin(
    Authenticated(user): Authenticated<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !user.is_admin() || user.status != "active" {
        return Err(laravel::abort(404));
    }
    let access = permissions::Access::of(&user).await?;
    if !access.allows(request.method().as_str(), request.uri().path()) {
        return Err(laravel::abort(403));
    }

    Ok(next.run(request).await)
}

/// Switched-off features answer 404, for staff and clients alike.
#[middleware]
pub async fn feature_gate(request: Request, next: Next) -> laravel::Result<Response> {
    if features::get().await?.hides(request.uri().path()) {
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

/// Writes the audit log: each request by staff that changes something and succeeds, in the admin area or while
/// signed in as a client. A request refused by validation changed nothing and isn't recorded.
#[middleware]
pub async fn audit_changes(session: Session, request: Request, next: Next) -> laravel::Result<Response> {
    let method = request.method().as_str().to_owned();
    if matches!(method.as_str(), "GET" | "HEAD" | "OPTIONS") {
        return Ok(next.run(request).await);
    }

    let user: Option<User> = request.user().await?;
    let impersonator = match &user {
        Some(_) => impersonation::impersonator(&session).await?,
        None => None,
    };
    let (actor, client) = match (user, impersonator) {
        (Some(client), Some(admin)) => (admin, Some(client)),
        (Some(user), None) if user.is_admin() => (user, None),
        _ => return Ok(next.run(request).await),
    };
    let path = request.uri().path().to_owned();
    // Named now: after a delete the record can't be looked up.
    let subject = audit::subject(&path).await?;
    let ip = Some(request.ip().to_string());
    let user_agent = request.header("user-agent").map(str::to_owned);

    let response = next.run(request).await;

    let detail = audit::take_detail(&session);
    let refused = response.extensions().get::<audit::Refused>().is_some();
    if response.status().is_client_error() || response.status().is_server_error() || refused {
        return Ok(response);
    }

    let (action, description) = audit::describe(&method, &path);
    audit::record(audit::Entry {
        actor: &actor,
        client: client.as_ref(),
        action,
        description,
        subject,
        detail,
        method: &method,
        path: &path,
        ip,
        user_agent,
    })
    .await?;

    Ok(response)
}
