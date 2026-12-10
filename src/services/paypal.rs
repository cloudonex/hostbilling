//! PayPal Orders v2: create an order, send the buyer to approve it, capture it when they return.

use laravel::http::client;
use serde_json::{Value, json};

use crate::actions::invoices::Invoice;

pub struct Paid {
    pub invoice_id: i64,
    pub reference: String,
    pub amount: i64,
}

fn base(sandbox: bool) -> &'static str {
    if sandbox {
        "https://api-m.sandbox.paypal.com"
    } else {
        "https://api-m.paypal.com"
    }
}

async fn token(client_id: &str, secret: &str, sandbox: bool) -> laravel::Result<String> {
    let response = client::post(format!("{}/v1/oauth2/token", base(sandbox)))
        .basic_auth(client_id, secret)
        .form([("grant_type", "client_credentials")])
        .await?;
    let body: Value = response.json()?;

    body["access_token"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| laravel::Error::msg("PayPal: could not authenticate with the configured credentials"))
}

pub async fn approval_url(
    client_id: &str,
    secret: &str,
    sandbox: bool,
    invoice: &Invoice,
    company: &str,
    return_base: &str,
) -> laravel::Result<String> {
    let token = token(client_id, secret, sandbox).await?;
    let value = format!("{}.{:02}", invoice.balance() / 100, invoice.balance() % 100);

    let response = client::post(format!("{}/v2/checkout/orders", base(sandbox)))
        .token(&token)
        .json(json!({
            "intent": "CAPTURE",
            "purchase_units": [{
                "reference_id": invoice.id.to_string(),
                "custom_id": invoice.id.to_string(),
                "invoice_id": invoice.number,
                "description": format!("{company} invoice {}", invoice.number),
                "amount": { "currency_code": invoice.currency, "value": value },
            }],
            "payment_source": { "paypal": { "experience_context": {
                "brand_name": company,
                "user_action": "PAY_NOW",
                "return_url": format!("{return_base}/payments/paypal/return"),
                "cancel_url": format!("{return_base}/client/invoices/{}", invoice.uuid),
            }}},
        }))
        .await?;
    let body: Value = response.json()?;

    body["links"]
        .as_array()
        .and_then(|links| {
            links
                .iter()
                .find(|link| matches!(link["rel"].as_str(), Some("payer-action" | "approve")))
        })
        .and_then(|link| link["href"].as_str())
        .map(str::to_owned)
        .ok_or_else(|| {
            laravel::Error::msg(format!(
                "PayPal: {}",
                body["message"].as_str().unwrap_or("order failed")
            ))
        })
}

pub async fn capture(client_id: &str, secret: &str, sandbox: bool, order_id: &str) -> laravel::Result<Option<Paid>> {
    let token = token(client_id, secret, sandbox).await?;
    let response = client::post(format!("{}/v2/checkout/orders/{order_id}/capture", base(sandbox)))
        .token(&token)
        .json(json!({}))
        .await?;
    let body: Value = response.json()?;

    if body["status"].as_str() != Some("COMPLETED") {
        return Ok(None);
    }

    let unit = &body["purchase_units"][0];
    let capture = &unit["payments"]["captures"][0];
    let invoice_id = capture["custom_id"]
        .as_str()
        .or(unit["custom_id"].as_str())
        .or(unit["reference_id"].as_str())
        .and_then(|id| id.parse().ok());
    let amount = capture["amount"]["value"].as_str().map(to_cents).unwrap_or(0);

    Ok(match (invoice_id, capture["id"].as_str()) {
        (Some(invoice_id), Some(reference)) => Some(Paid {
            invoice_id,
            reference: reference.to_owned(),
            amount,
        }),
        _ => None,
    })
}

fn to_cents(value: &str) -> i64 {
    let (whole, fraction) = value.split_once('.').unwrap_or((value, "0"));
    let fraction = format!("{fraction:0<2}");

    whole.parse::<i64>().unwrap_or(0) * 100 + fraction[..2].parse::<i64>().unwrap_or(0)
}
