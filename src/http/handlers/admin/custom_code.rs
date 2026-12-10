//! Code for analytics, live chat and similar services, added to the website and client portal pages.
//! Only administrators may change it: it runs in every visitor's and client's browser.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::support::i18n;
use crate::support::settings::{self, CustomCode};

pub async fn edit() -> laravel::Result<Page> {
    let code = settings::custom_code().await?;

    Ok(inertia::render("Admin/CustomCode", props! { code }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CustomCodeForm {
    #[validate(max_length(20000))]
    pub website_head: Option<String>,
    #[validate(max_length(20000))]
    pub website_body: Option<String>,
    #[validate(max_length(20000))]
    pub portal_head: Option<String>,
    #[validate(max_length(20000))]
    pub portal_body: Option<String>,
}

pub async fn update(Valid(form): Valid<CustomCodeForm>) -> laravel::Result<Redirect> {
    settings::put_custom_code(&CustomCode {
        website_head: trimmed(form.website_head),
        website_body: trimmed(form.website_body),
        portal_head: trimmed(form.portal_head),
        portal_body: trimmed(form.portal_body),
    })
    .await?;
    inertia::flash("success", i18n::t("Custom code saved."))?;

    Ok(Redirect::to("/admin/settings/custom-code"))
}

fn trimmed(code: Option<String>) -> String {
    code.as_deref().map(str::trim).unwrap_or_default().to_owned()
}
