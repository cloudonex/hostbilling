//! The European Commission's VIES service, which says whether an EU VAT number is registered.

use laravel::http::client;
use serde_json::Value;

/// `Some(valid)` when VIES answered; `None` when it or the member state's register couldn't be reached.
pub async fn registered(number: &str) -> Option<bool> {
    let (prefix, rest) = number.split_at(2);
    let url = format!("https://ec.europa.eu/taxation_customs/vies/rest-api/ms/{prefix}/vat/{rest}");

    let response = client::get(&url)
        .timeout(std::time::Duration::from_secs(8))
        .await
        .ok()
        .filter(|response| response.successful())?;
    let body: Value = response.json().ok()?;

    match body["userError"].as_str() {
        Some("VALID") | Some("INVALID") | None => body["isValid"].as_bool(),
        Some(_) => None,
    }
}
