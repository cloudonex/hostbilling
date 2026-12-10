//! Stripe Checkout. A payment is trusted only after the session is read back from Stripe's API.

use laravel::http::client;
use serde_json::Value;

use crate::actions::invoices::Invoice;

const API: &str = "https://api.stripe.com/v1";

pub struct Paid {
    pub invoice_id: i64,
    pub reference: String,
    pub amount: i64,
}

pub async fn checkout_url(
    secret: &str,
    invoice: &Invoice,
    company: &str,
    return_base: &str,
) -> laravel::Result<String> {
    let amount = invoice.balance().to_string();
    let invoice_id = invoice.id.to_string();
    let currency = invoice.currency.to_lowercase();
    let name = format!("{company} invoice {}", invoice.number);
    let success = format!("{return_base}/payments/stripe/return?session_id={{CHECKOUT_SESSION_ID}}");
    let cancel = format!("{return_base}/client/invoices/{}", invoice.uuid);

    let response = client::post(format!("{API}/checkout/sessions"))
        .basic_auth(secret, "")
        .form([
            ("mode", "payment"),
            ("success_url", success.as_str()),
            ("cancel_url", cancel.as_str()),
            ("client_reference_id", invoice_id.as_str()),
            ("metadata[invoice_id]", invoice_id.as_str()),
            ("line_items[0][quantity]", "1"),
            ("line_items[0][price_data][currency]", currency.as_str()),
            ("line_items[0][price_data][unit_amount]", amount.as_str()),
            ("line_items[0][price_data][product_data][name]", name.as_str()),
        ])
        .await?;

    let body: Value = response.json()?;

    body["url"].as_str().map(str::to_owned).ok_or_else(|| error(&body))
}

pub async fn paid_session(secret: &str, session_id: &str) -> laravel::Result<Option<Paid>> {
    let response = client::get(format!("{API}/checkout/sessions/{session_id}"))
        .basic_auth(secret, "")
        .await?;
    let body: Value = response.json()?;

    if body["payment_status"].as_str() != Some("paid") {
        return Ok(None);
    }

    let invoice_id = body["metadata"]["invoice_id"].as_str().and_then(|id| id.parse().ok());
    let reference = body["payment_intent"].as_str().or(body["id"].as_str());

    Ok(match (invoice_id, reference) {
        (Some(invoice_id), Some(reference)) => Some(Paid {
            invoice_id,
            reference: reference.to_owned(),
            amount: body["amount_total"].as_i64().unwrap_or(0),
        }),
        _ => None,
    })
}

fn error(body: &Value) -> laravel::Error {
    let message = body["error"]["message"]
        .as_str()
        .unwrap_or("Stripe rejected the request");

    laravel::Error::msg(format!("Stripe: {message}"))
}
