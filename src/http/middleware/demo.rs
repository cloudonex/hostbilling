use laravel::http::{Next, middleware};
use laravel::inertia;
use laravel::prelude::*;

use crate::config::demo;
use crate::support::i18n::{self, tk};

/// Refuses what a shared demo mustn't allow: anything a visitor could use to lock others out, to reach
/// other servers, to put files or scripts in front of other visitors, or to change the demo's language.
#[middleware]
pub async fn demo_guard(request: Request, next: Next) -> laravel::Result<Response> {
    if !demo::enabled() {
        return Ok(next.run(request).await);
    }
    let Some(reason) = refusal(
        request.method().as_str(),
        request.uri().path(),
        request.header("content-type").unwrap_or_default(),
    ) else {
        return Ok(next.run(request).await);
    };

    if request.header("X-Inertia").is_some() {
        inertia::flash("error", i18n::t(reason))?;
        return Ok(Redirect::back().into_response());
    }

    Err(laravel::abort_with(403, i18n::t(reason)))
}

pub fn refusal(method: &str, path: &str, content_type: &str) -> Option<&'static str> {
    if matches!(method, "GET" | "HEAD" | "OPTIONS") {
        return None;
    }
    let under = |prefix: &str| path == prefix || path.starts_with(&format!("{prefix}/"));

    if content_type.starts_with("multipart/form-data") || under("/admin/media") {
        Some(tk("Uploading and deleting files is turned off in the demo."))
    } else if path == "/locale" || under("/admin/settings/localisation") {
        Some(tk("The demo is shown in English only."))
    } else if under("/client/account") || under("/admin/profile") || under("/admin/staff") || under("/admin/roles") {
        Some(tk("Accounts, passwords and staff can't be changed in the demo."))
    } else if under("/admin/servers") {
        Some(tk("Servers can't be added or changed in the demo."))
    } else if under("/admin/settings/custom-code") {
        Some(tk("Custom code can't be changed in the demo."))
    } else if under("/admin/settings/features") {
        Some(tk("Features can't be switched on or off in the demo."))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::refusal;

    #[test]
    fn reading_is_always_allowed() {
        assert_eq!(refusal("GET", "/admin/staff", ""), None);
    }

    #[test]
    fn risky_changes_are_refused() {
        assert!(refusal("POST", "/admin/tickets/1/replies", "multipart/form-data; boundary=x").is_some());
        assert!(refusal("PUT", "/locale", "application/json").is_some());
        assert!(refusal("PUT", "/client/account/password", "application/json").is_some());
        assert!(refusal("PUT", "/admin/profile/password", "application/json").is_some());
        assert!(refusal("POST", "/admin/servers/1/test", "application/json").is_some());
        assert!(refusal("DELETE", "/admin/media/1", "").is_some());
        assert!(refusal("PUT", "/admin/settings/custom-code", "application/json").is_some());
        assert!(refusal("PUT", "/admin/settings/features", "application/json").is_some());
    }

    #[test]
    fn the_rest_of_the_demo_works() {
        assert_eq!(refusal("POST", "/admin/invoices", "application/json"), None);
        assert_eq!(refusal("PUT", "/admin/settings", "application/json"), None);
        assert_eq!(refusal("POST", "/cart/domains", "application/json"), None);
    }
}
