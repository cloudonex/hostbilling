//! Choose features: switch parts of the app on or off.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::support::features::{self, FEATURES, Features};
use crate::support::i18n;

pub async fn edit() -> laravel::Result<Page> {
    let current = features::get().await?;
    let switches: Vec<_> = FEATURES
        .iter()
        .map(|(key, name, description)| {
            json!({ "key": key, "name": i18n::t(name), "description": i18n::t(description), "on": current.on(key) })
        })
        .collect();

    Ok(inertia::render("Admin/FeatureSettings", props! { switches }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct FeaturesForm {
    #[serde(default)]
    pub affiliates: bool,
    #[serde(default)]
    pub quotes: bool,
    #[serde(default)]
    pub tickets: bool,
    #[serde(default)]
    pub help: bool,
    #[serde(default)]
    pub announcements: bool,
    #[serde(default)]
    pub credit: bool,
}

pub async fn update(Valid(form): Valid<FeaturesForm>) -> laravel::Result<Redirect> {
    features::put(&Features {
        affiliates: form.affiliates,
        quotes: form.quotes,
        tickets: form.tickets,
        help: form.help,
        announcements: form.announcements,
        credit: form.credit,
    })
    .await?;
    inertia::flash("success", i18n::t("Features saved."))?;

    Ok(Redirect::to("/admin/settings/features"))
}
