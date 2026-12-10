use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::support::i18n;
use crate::support::tax::{self, EU_COUNTRIES, Rate, TaxSettings};

pub async fn edit() -> laravel::Result<Page> {
    let tax = tax::settings().await?;
    let presets = tax::presets();

    Ok(inertia::render("Admin/TaxSettings", props! { tax, presets }))
}

#[laravel::input]
pub struct RateInput {
    #[transform(uppercase)]
    #[validate(max_length(2))]
    pub country: Option<String>,
    #[transform(uppercase)]
    #[validate(max_length(10))]
    pub state: Option<String>,
    #[validate(required, max_length(40))]
    pub name: String,
    /// Thousandths of a percent.
    #[validate(min_value(0), max_value(100000))]
    pub rate: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TaxForm {
    #[validate(required, one_of("none", "rates", "eu_vat", "india_gst"))]
    pub system: String,
    #[transform(uppercase)]
    #[validate(max_length(2))]
    pub country: Option<String>,
    #[transform(uppercase)]
    #[validate(max_length(10))]
    pub state: Option<String>,
    #[validate(max_length(50))]
    pub registration_number: Option<String>,
    #[serde(default)]
    pub prices_include_tax: bool,
    #[serde(default)]
    pub eu_oss: bool,
    #[serde(default)]
    pub vies_check: bool,
    #[validate(max_items(500))]
    #[serde(default)]
    pub rates: Vec<RateInput>,
}

pub async fn update(Valid(form): Valid<TaxForm>) -> laravel::Result<Redirect> {
    let country = form.country.clone().unwrap_or_default();
    let state = form.state.clone().unwrap_or_default();

    if form.system == "eu_vat" && !EU_COUNTRIES.contains(&country.as_str()) {
        invalid!(country => i18n::t("EU VAT needs a business country in the EU."));
    }
    if form.system == "india_gst" && (country != "IN" || state.is_empty()) {
        invalid!(state => i18n::t("India GST needs your business's state."));
    }
    if form.system == "rates" && form.rates.is_empty() {
        invalid!(rates => i18n::t("Add at least one rate, or turn tax off."));
    }

    let settings = TaxSettings {
        system: form.system,
        country,
        state,
        registration_number: form.registration_number.unwrap_or_default().trim().to_owned(),
        prices_include_tax: form.prices_include_tax,
        eu_oss: form.eu_oss,
        vies_check: form.vies_check,
        rates: form
            .rates
            .into_iter()
            .map(|rate| Rate {
                country: rate.country.unwrap_or_default(),
                state: rate.state.unwrap_or_default(),
                name: rate.name.trim().to_owned(),
                rate: rate.rate,
            })
            .collect(),
    };
    tax::put(&settings).await?;
    inertia::flash(
        "success",
        i18n::t("Tax settings saved. New invoices use them; existing invoices keep their taxes."),
    )?;

    Ok(Redirect::to("/admin/settings/tax"))
}
