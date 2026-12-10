//! Checking the tax number a client gives: VAT numbers against VIES in the EU, GSTINs by their format.

use laravel::validation::invalid;

use crate::services::vies;
use crate::support::i18n;
use crate::support::tax::{self, EU_COUNTRIES};

pub struct Checked {
    pub tax_id: Option<String>,
    /// `valid`, `unverified` (accepted without a register to confirm it) or empty when there's no number.
    pub status: &'static str,
}

/// Checks a client's tax number when it or their country changed; an unchanged one keeps its status, so saving a
/// profile doesn't ask VIES again.
pub async fn for_client(
    client: Option<&crate::models::User>,
    tax_id: Option<&str>,
    country: Option<&str>,
) -> laravel::Result<Checked> {
    let checked = |status: &'static str| Checked {
        tax_id: client.and_then(|client| client.tax_id.clone()),
        status,
    };
    if let Some(client) = client
        && client.tax_id.as_deref() == tax_id.map(str::trim).filter(|id| !id.is_empty())
        && client.country.as_deref() == country
    {
        return Ok(checked(match client.tax_id_status.as_str() {
            "valid" => "valid",
            "" => "",
            _ => "unverified",
        }));
    }

    check(tax_id, country).await
}

/// Tidies a client's tax number and checks it for the tax system in use. An invalid number fails as a
/// `tax_id` validation error.
pub async fn check(tax_id: Option<&str>, country: Option<&str>) -> laravel::Result<Checked> {
    let tidy: String = tax_id
        .unwrap_or_default()
        .chars()
        .filter(|char| char.is_ascii_alphanumeric())
        .collect::<String>()
        .to_uppercase();
    if tidy.is_empty() {
        return Ok(Checked {
            tax_id: None,
            status: "",
        });
    }

    let settings = tax::settings().await?;
    let country = country.map(|country| country.trim().to_uppercase()).unwrap_or_default();

    if settings.system == "eu_vat" && EU_COUNTRIES.contains(&country.as_str()) {
        return eu_vat_number(tidy, &country, settings.vies_check).await;
    }
    if settings.system == "india_gst" && country == "IN" && !is_gstin(&tidy) {
        invalid!(tax_id => i18n::t("Enter a 15-character GSTIN, like 27AAPFU0939F1ZV."));
    }

    Ok(Checked {
        tax_id: Some(tidy),
        status: "unverified",
    })
}

async fn eu_vat_number(tidy: String, country: &str, vies_check: bool) -> laravel::Result<Checked> {
    let prefix = if country == "GR" { "EL" } else { country };
    let number = if tidy.starts_with(|char: char| char.is_ascii_digit()) {
        format!("{prefix}{tidy}")
    } else {
        tidy
    };

    if !(4..=14).contains(&number.len()) || tax::vat_number_country(&number).is_none() {
        invalid!(tax_id => i18n::t("Enter a VAT number with its country code, like DE123456789."));
    }
    if tax::vat_number_country(&number).as_deref() != Some(country) {
        invalid!(tax_id => i18n::t("This VAT number belongs to a different country from your address."));
    }

    let status = match vies_check.then(|| vies::registered(&number)) {
        Some(check) => match check.await {
            Some(true) => "valid",
            Some(false) => invalid!(tax_id => i18n::t("This VAT number isn't registered in the EU's VIES database.")),
            None => "unverified",
        },
        None => "unverified",
    };

    Ok(Checked {
        tax_id: Some(number),
        status,
    })
}

/// The shape of an Indian GSTIN: state code, PAN, entity number, `Z`, check character.
fn is_gstin(number: &str) -> bool {
    let bytes = number.as_bytes();
    bytes.len() == 15
        && bytes[..2].iter().all(u8::is_ascii_digit)
        && bytes[2..7].iter().all(u8::is_ascii_uppercase)
        && bytes[7..11].iter().all(u8::is_ascii_digit)
        && bytes[11].is_ascii_uppercase()
        && bytes[12].is_ascii_alphanumeric()
        && bytes[13] == b'Z'
        && bytes[14].is_ascii_alphanumeric()
}
