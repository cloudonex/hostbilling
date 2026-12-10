use laravel::inertia;
use laravel::prelude::*;

use crate::support::i18n;
use crate::support::settings::{self, Support};

#[laravel::input]
#[validate(authenticated)]
pub struct SupportForm {
    #[validate(min_value(0), max_value(365))]
    pub auto_close_days: i64,
    #[serde(default)]
    pub client_attachments: bool,
}

pub async fn update(Valid(form): Valid<SupportForm>) -> laravel::Result<Redirect> {
    settings::put_support(&Support {
        auto_close_days: form.auto_close_days,
        client_attachments: form.client_attachments,
    })
    .await?;
    inertia::flash("success", i18n::t("Support settings saved."))?;

    Ok(Redirect::to("/admin/ticket-departments"))
}
