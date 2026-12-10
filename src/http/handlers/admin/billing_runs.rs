use laravel::inertia;
use laravel::prelude::*;

use crate::actions::renewals;
use crate::support::i18n;

pub async fn store() -> laravel::Result<Redirect> {
    let summary = renewals::run().await?;

    inertia::flash(
        "success",
        i18n::t_with(
            "Billing run finished: :invoices renewal invoice(s) created, :suspended service(s) queued for suspension.",
            &[("invoices", &summary.invoices), ("suspended", &summary.suspended)],
        ),
    )?;

    Ok(Redirect::back())
}
