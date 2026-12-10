use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;
use crate::support::{branding, i18n, settings};

pub struct HandleInertiaRequests;

/// Set when someone changes language, so the next page replaces the translations cached in the browser.
pub const REFRESH_TRANSLATIONS: &str = "refresh_translations";

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let settings = settings::get().await?;
        let branding = branding::get().await?;
        let session = request.session()?.clone();
        let current = i18n::current();
        let staff = user.as_ref().is_some_and(User::is_admin);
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
                "affiliates": settings.affiliate_enabled,
            }),
            branding => branding.shared(),
            locale => json!({
                "current": current,
                "dir": i18n::direction(&current),
                "default": settings.default_locale,
                "switcher": switcher,
                "languages": choices.iter().map(language).collect::<Vec<_>>(),
                // Staff may pick any installed language for themselves.
                "all": if staff {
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
            }),
            cart => inertia::lazy(async move || session.get::<String>("cart_id")),
            nav => inertia::lazy(async || -> laravel::Result<serde_json::Value> {
                let groups = crate::support::catalog::visible_groups().await?;
                let pages = crate::http::handlers::site::footer_pages().await?;
                let header = crate::http::handlers::site::header_pages().await?;
                Ok(json!({
                    "groups": groups.into_iter().map(|group| json!({ "name": group.name, "slug": group.slug, "storefront": group.storefront })).collect::<Vec<_>>(),
                    "pages": pages,
                    "header": header,
                }))
            }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
