//! Availability lookups over RDAP (rdap.org bootstraps to the registry), so search works before a registrar is set up.

use laravel::http::client;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Available,
    Taken,
    Unknown,
}

pub async fn check(domain: &str) -> Availability {
    let url = format!("https://rdap.org/domain/{domain}");

    match client::get(&url)
        .header("Accept", "application/rdap+json")
        .timeout(std::time::Duration::from_secs(8))
        .await
    {
        Ok(response) if response.status() == 404 => Availability::Available,
        Ok(response) if response.successful() => Availability::Taken,
        _ => Availability::Unknown,
    }
}
