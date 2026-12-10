use laravel::auth::Authenticated;
use laravel::inertia::{self, HttpResponse};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::invoices;
use crate::models::User;
use crate::services::{paypal, stripe};
use crate::support::settings;
use crate::support::{i18n, keys};

/// Sends the client to Stripe or PayPal to pay an invoice's balance.
pub async fn create(
    Authenticated(user): Authenticated<User>,
    Params((key, gateway)): Params<(Uuid, String)>,
) -> laravel::Result<HttpResponse> {
    let invoice_id = keys::invoice(key).await?;
    let invoice = invoices::find(invoice_id)
        .await?
        .filter(|invoice| invoice.user_id == user.id as i64)
        .or_abort(404)?;
    let back = format!("/client/invoices/{key}");

    if invoice.status != "unpaid" || invoice.balance() == 0 {
        return inertia::location(&back);
    }

    let settings = settings::get().await?;
    let secrets = settings::secrets().await?;
    let base = laravel::config().app.url.trim_end_matches('/').to_owned();

    let url = match gateway.as_str() {
        "stripe" if settings.stripe_enabled => {
            stripe::checkout_url(&secrets.stripe_secret_key, &invoice, &settings.company_name, &base).await
        }
        "paypal" if settings.paypal_enabled => {
            paypal::approval_url(
                &settings.paypal_client_id,
                &secrets.paypal_secret,
                settings.paypal_sandbox,
                &invoice,
                &settings.company_name,
                &base,
            )
            .await
        }
        _ => return Err(laravel::abort(404)),
    };

    match url {
        Ok(url) => inertia::location(&url),
        Err(error) => {
            tracing::error!(%error, invoice_id, gateway, "payment gateway failed");
            inertia::flash(
                "error",
                i18n::t("We couldn't reach the payment provider. Please try again or choose another method."),
            )?;
            inertia::location(&back)
        }
    }
}

#[laravel::query]
pub struct StripeReturn {
    pub session_id: Option<String>,
}

pub async fn stripe_return(Query(query): Query<StripeReturn>) -> laravel::Result<Redirect> {
    let session_id = query.session_id.or_abort(404)?;
    let secrets = settings::secrets().await?;
    let paid = stripe::paid_session(&secrets.stripe_secret_key, &session_id)
        .await?
        .or_abort(404)?;

    invoices::apply_payment(paid.invoice_id, "stripe", Some(&paid.reference), paid.amount, 0, None).await?;
    inertia::flash("success", i18n::t("Payment received. Thank you!"))?;

    let key = keys::invoice_key(paid.invoice_id).await?;

    Ok(Redirect::to(format!("/client/invoices/{key}")))
}

/// Stripe's `checkout.session.completed` webhook. The event is only a hint: the session is re-read from Stripe.
pub async fn stripe_webhook(request: Request) -> laravel::Result<StatusCode> {
    let event: serde_json::Value = request.json()?;

    if event["type"].as_str() != Some("checkout.session.completed") {
        return Ok(StatusCode::OK);
    }

    let Some(session_id) = event["data"]["object"]["id"].as_str() else {
        return Ok(StatusCode::OK);
    };
    let secrets = settings::secrets().await?;

    if let Some(paid) = stripe::paid_session(&secrets.stripe_secret_key, session_id).await? {
        invoices::apply_payment(paid.invoice_id, "stripe", Some(&paid.reference), paid.amount, 0, None).await?;
    }

    Ok(StatusCode::OK)
}

#[laravel::query]
pub struct PaypalReturn {
    pub token: Option<String>,
}

pub async fn paypal_return(Query(query): Query<PaypalReturn>) -> laravel::Result<Redirect> {
    let order_id = query.token.or_abort(404)?;
    let settings = settings::get().await?;
    let secrets = settings::secrets().await?;

    let Some(paid) = paypal::capture(
        &settings.paypal_client_id,
        &secrets.paypal_secret,
        settings.paypal_sandbox,
        &order_id,
    )
    .await?
    else {
        inertia::flash("error", i18n::t("PayPal didn't complete the payment."))?;
        return Ok(Redirect::to("/client/invoices"));
    };

    invoices::apply_payment(paid.invoice_id, "paypal", Some(&paid.reference), paid.amount, 0, None).await?;
    inertia::flash("success", i18n::t("Payment received. Thank you!"))?;

    let key = keys::invoice_key(paid.invoice_id).await?;

    Ok(Redirect::to(format!("/client/invoices/{key}")))
}
