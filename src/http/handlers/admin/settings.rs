use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::support::i18n;
use crate::support::settings::{self, Settings};

pub async fn edit() -> laravel::Result<Page> {
    let settings = settings::get().await?;
    let secrets = settings::secrets().await?;
    let configured = serde_json::json!({
        "stripe_secret_key": !secrets.stripe_secret_key.is_empty(),
        "paypal_secret": !secrets.paypal_secret.is_empty(),
    });
    let webhook_url = format!(
        "{}/api/webhooks/stripe",
        laravel::config().app.url.trim_end_matches('/')
    );

    Ok(inertia::render(
        "Admin/Settings",
        props! { settings, configured, webhook_url },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SettingsForm {
    pub settings: Settings,
    pub stripe_secret_key: Option<String>,
    pub paypal_secret: Option<String>,
}

pub async fn update(Valid(form): Valid<SettingsForm>) -> laravel::Result<Redirect> {
    settings::put(&form.settings).await?;

    if form.stripe_secret_key.is_some() || form.paypal_secret.is_some() {
        let mut secrets = settings::secrets().await?;

        if let Some(key) = form.stripe_secret_key {
            secrets.stripe_secret_key = key.trim().to_owned();
        }
        if let Some(secret) = form.paypal_secret {
            secrets.paypal_secret = secret.trim().to_owned();
        }

        settings::put_secrets(&secrets).await?;
    }

    inertia::flash("success", i18n::t("Settings saved."))?;

    Ok(Redirect::to("/admin/settings"))
}
