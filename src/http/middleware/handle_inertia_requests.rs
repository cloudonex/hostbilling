use laravel::db;
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::config::demo;
use crate::http::handlers::impersonation;
use crate::models::User;
use crate::support::{branding, features, i18n, permissions, settings};

pub struct HandleInertiaRequests;

/// Set when someone changes language, so the next page replaces the translations cached in the browser.
pub const REFRESH_TRANSLATIONS: &str = "refresh_translations";

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let impersonator = match &user {
            Some(_) => impersonation::impersonator(request.session()?).await?,
            None => None,
        };
        let settings = settings::get().await?;
        let branding = branding::get().await?;
        let features = features::get().await?;
        // Custom code goes into the HTML document, which only a full page load renders.
        if request.header("X-Inertia").is_none() {
            share_custom_code(request.uri().path()).await?;
        }
        let session = request.session()?.clone();
        let current = i18n::current();
        let staff = user.as_ref().is_some_and(User::is_admin);
        let access = match &user {
            Some(user) if staff => permissions::Access::of(user).await?,
            _ => permissions::Access::default(),
        };
        // Tickets waiting on staff, for the badge beside Tickets in the admin menu.
        let awaiting: Option<i64> = if features.tickets && access.can("tickets.view") {
            db::query!("SELECT COUNT(*) FROM tickets WHERE status IN ('open', 'customer_reply')")
                .scalar()
                .await?
        } else {
            None
        };
        let switcher = settings.language_switcher;
        let choices = if switcher {
            settings.website_locales()
        } else {
            Vec::new()
        };
        // A language change, or a page that noticed its cached translations are for another language.
        let refresh = request.session()?.pull::<bool>(REFRESH_TRANSLATIONS).unwrap_or(false)
            || request.header("x-refresh-translations").is_some();
        let language = |code: &String| json!({ "code": code, "name": i18n::name(code) });

        Ok(props! {
            app => json!({
                "name": settings.company_name,
                "currency": settings.currency,
                "symbol": settings.currency_symbol,
                "affiliates": features.affiliates,
            }),
            branding => branding.shared(),
            features => features.shared(),
            locale => json!({
                "current": current,
                "dir": i18n::direction(&current),
                "default": settings.default_locale,
                "switcher": switcher,
                "languages": choices.iter().map(language).collect::<Vec<_>>(),
                // Staff may pick any installed language for themselves.
                "all": if staff && !demo::enabled() {
                    i18n::languages().iter().map(|l| json!({ "code": l.code, "name": l.name })).collect()
                } else {
                    Vec::new()
                },
            }),
            translations => inertia::once(async move || json!({
                "locale": current,
                "messages": i18n::messages(&current),
            }))
            .fresh_if(refresh),
            auth => json!({
                "user": user.map(|user| json!({
                    "id": user.id,
                    "name": user.name,
                    "email": user.email,
                    "role": user.role,
                    "credit": user.credit,
                })),
                // What this member of staff may do, so the admin panel shows only that.
                "access": staff.then_some(access),
                "tickets_awaiting": awaiting,
                // The administrator signed in as this client, for the banner that takes them back.
                "impersonator": impersonator.map(|admin| json!({ "name": admin.name })),
            }),
            demo => demo::enabled().then(|| json!({
                "admin": demo::ADMIN_EMAIL,
                "client": demo::CLIENT_EMAIL,
                "password": demo::PASSWORD,
            })),
            cart => inertia::lazy(async move || session.get::<String>("cart_id")),
            nav => inertia::lazy(crate::support::menus::menus),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// The administrator's custom code for this page's area, for `resources/views/app.html`. `area` is set only
/// when some code exists, so the frontend reloads the page when a visit crosses into another area.
async fn share_custom_code(path: &str) -> laravel::Result<()> {
    let code = settings::custom_code().await?;
    if code.is_empty() {
        return Ok(());
    }
    let area = settings::code_area(path);
    let (head, body) = code.for_area(area);
    laravel::view::share(
        "custom_code",
        serde_json::json!({ "area": area, "head": head, "body": body }),
    );

    Ok(())
}
