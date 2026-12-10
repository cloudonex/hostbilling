//! Which taxes an invoice carries, from the business's tax settings and where the customer is.
//!
//! Rates are in thousandths of a percent (`1000` is 1%), so Québec's 9.975% QST is exact.

use laravel::db;
use serde::{Deserialize, Serialize};

use crate::support::i18n::tk;

/// 100% in the units rates use.
pub const HUNDRED_PERCENT: i64 = 100_000;

pub const EU_COUNTRIES: [&str; 27] = [
    "AT", "BE", "BG", "CY", "CZ", "DE", "DK", "EE", "ES", "FI", "FR", "GR", "HR", "HU", "IE", "IT", "LT", "LU", "LV",
    "MT", "NL", "PL", "PT", "RO", "SE", "SI", "SK",
];

/// Indian union territories without a legislature charge UTGST in place of SGST.
const INDIAN_UNION_TERRITORIES: [&str; 5] = ["AN", "CH", "DH", "LA", "LD"];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaxSettings {
    /// `none`, `rates` (a table by country and state), `eu_vat` or `india_gst`.
    pub system: String,
    /// Where the business is, as an ISO country code.
    pub country: String,
    /// The business's state or province code, where it matters (India).
    pub state: String,
    /// Printed on invoices: a VAT number, GSTIN, GST/HST number or similar.
    pub registration_number: String,
    /// Prices already include tax, which invoices then show as included.
    pub prices_include_tax: bool,
    /// EU: registered for the One-Stop Shop, so consumers elsewhere in the EU pay their own country's rate.
    pub eu_oss: bool,
    /// EU: check customers' VAT numbers with the European Commission's VIES service.
    pub vies_check: bool,
    pub rates: Vec<Rate>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rate {
    /// Empty matches every country.
    pub country: String,
    /// Empty matches the whole country.
    pub state: String,
    pub name: String,
    pub rate: i64,
}

impl Rate {
    fn new(country: &str, state: &str, name: &str, rate: i64) -> Self {
        Self {
            country: country.into(),
            state: state.into(),
            name: name.into(),
            rate,
        }
    }
}

/// The customer as tax sees them.
#[derive(Clone, Debug, Default)]
pub struct Customer {
    pub country: Option<String>,
    pub state: Option<String>,
    /// A business tax number the customer gave and that hasn't failed a check.
    pub tax_id: Option<String>,
    pub exempt: bool,
}

impl Customer {
    pub fn of(user: &crate::models::User) -> Self {
        Self {
            country: user.country.clone(),
            state: user.state.clone(),
            tax_id: user.tax_id.clone().filter(|_| user.tax_id_status != "invalid"),
            exempt: user.tax_exempt,
        }
    }

    fn country(&self) -> Option<String> {
        normalized(self.country.as_deref())
    }

    fn state(&self) -> Option<String> {
        normalized(self.state.as_deref())
    }
}

fn normalized(code: Option<&str>) -> Option<String> {
    code.map(|code| code.trim().to_uppercase())
        .filter(|code| !code.is_empty())
}

/// A tax an invoice carries; `amount` is filled in once the lines are known.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub name: String,
    pub rate: i64,
    #[serde(default)]
    pub amount: i64,
}

/// The taxes for one customer, and the note an invoice needs when it carries none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub lines: Vec<Line>,
    /// Untranslated; shown through the translator.
    pub note: Option<&'static str>,
    pub inclusive: bool,
}

pub fn plan(settings: &TaxSettings, customer: &Customer) -> Plan {
    let mut plan = Plan {
        inclusive: settings.prices_include_tax,
        ..Plan::default()
    };

    if settings.system == "none" || settings.system.is_empty() {
        return plan;
    }
    if customer.exempt {
        plan.note = Some(tk("Tax exempt customer."));
        return plan;
    }

    let rates: Vec<&Rate> = match settings.system.as_str() {
        "eu_vat" => return eu_vat(settings, customer, plan),
        "india_gst" => return india_gst(settings, customer, plan),
        _ => by_location(&settings.rates, customer, &settings.country),
    };
    plan.lines = rates.into_iter().map(|rate| line(&rate.name, rate.rate)).collect();
    plan
}

fn line(name: &str, rate: i64) -> Line {
    Line {
        name: name.into(),
        rate,
        amount: 0,
    }
}

/// Rates for the customer's state if there are any, otherwise for their whole country, plus rates for everyone.
/// A customer with no country is taxed as if they were in the business's country.
fn by_location<'a>(rates: &'a [Rate], customer: &Customer, home: &str) -> Vec<&'a Rate> {
    let country = customer.country().unwrap_or_else(|| home.to_uppercase());
    let state = customer.state();
    let in_country = |rate: &&Rate| rate.country.eq_ignore_ascii_case(&country);

    let for_state: Vec<&Rate> = rates
        .iter()
        .filter(in_country)
        .filter(|rate| !rate.state.is_empty() && Some(rate.state.to_uppercase()) == state)
        .collect();
    let local = if for_state.is_empty() {
        rates
            .iter()
            .filter(in_country)
            .filter(|rate| rate.state.is_empty())
            .collect()
    } else {
        for_state
    };

    rates
        .iter()
        .filter(|rate| rate.country.is_empty())
        .chain(local)
        .collect()
}

fn country_rate<'a>(rates: &'a [Rate], country: &str) -> Option<&'a Rate> {
    rates
        .iter()
        .find(|rate| rate.country.eq_ignore_ascii_case(country) && rate.state.is_empty())
}

fn eu_vat(settings: &TaxSettings, customer: &Customer, mut plan: Plan) -> Plan {
    let home = settings.country.to_uppercase();
    let country = customer.country().unwrap_or_else(|| home.clone());
    let home_rate = || country_rate(&settings.rates, &home);

    let rate = if country == home {
        home_rate()
    } else if !EU_COUNTRIES.contains(&country.as_str()) {
        plan.note = Some(tk("VAT not charged: the customer is outside the EU."));
        None
    } else if customer
        .tax_id
        .as_deref()
        .is_some_and(|id| vat_number_country(id) == Some(country.clone()))
    {
        plan.note = Some(tk(
            "Reverse charge: VAT to be accounted for by the customer (Article 196, Council Directive 2006/112/EC).",
        ));
        None
    } else if settings.eu_oss {
        country_rate(&settings.rates, &country)
    } else {
        home_rate()
    };

    plan.lines = rate.map(|rate| line(&rate.name, rate.rate)).into_iter().collect();
    plan
}

/// The EU country a VAT number belongs to, from its prefix (Greece's numbers start with `EL`).
pub fn vat_number_country(number: &str) -> Option<String> {
    let prefix = number.trim().get(..2)?.to_uppercase();
    let country = if prefix == "EL" { "GR".to_owned() } else { prefix };
    EU_COUNTRIES.contains(&country.as_str()).then_some(country)
}

fn india_gst(settings: &TaxSettings, customer: &Customer, mut plan: Plan) -> Plan {
    let rate = country_rate(&settings.rates, "IN").map_or(18_000, |rate| rate.rate);
    let country = customer.country().unwrap_or_else(|| "IN".into());

    if country != "IN" {
        plan.note = Some(tk("Supply meant for export under LUT without payment of IGST."));
        return plan;
    }

    let home = settings.state.to_uppercase();
    let intra_state = customer.state().is_none_or(|state| state == home);
    plan.lines = if intra_state {
        let state_tax = if INDIAN_UNION_TERRITORIES.contains(&home.as_str()) {
            "UTGST"
        } else {
            "SGST"
        };
        vec![line("CGST", rate / 2), line(state_tax, rate - rate / 2)]
    } else {
        vec![line("IGST", rate)]
    };
    plan
}

/// Fills in each tax's amount for a taxable total. With inclusive prices the tax comes out of the total.
pub fn amounts(lines: &[Line], taxable: i64, inclusive: bool) -> Vec<Line> {
    let combined: i64 = lines.iter().map(|line| line.rate).sum();
    lines
        .iter()
        .map(|line| {
            let amount = if inclusive {
                rounded(taxable * line.rate, HUNDRED_PERCENT + combined)
            } else {
                rounded(taxable * line.rate, HUNDRED_PERCENT)
            };
            Line { amount, ..line.clone() }
        })
        .collect()
}

/// Divides, rounding halves away from zero.
fn rounded(numerator: i64, denominator: i64) -> i64 {
    let half = denominator / 2;
    if numerator >= 0 {
        (numerator + half) / denominator
    } else {
        (numerator - half) / denominator
    }
}

pub struct Totals {
    pub lines: Vec<Line>,
    pub tax: i64,
    pub total: i64,
}

/// What a document comes to: `net` is everything after discounts, `taxable` the part tax applies to.
pub fn totals(lines: &[Line], net: i64, taxable: i64, inclusive: bool) -> Totals {
    let lines = amounts(lines, taxable, inclusive);
    let tax = lines.iter().map(|line| line.amount).sum();
    let total = if inclusive { net } else { net + tax };
    Totals { lines, tax, total }
}

pub async fn settings() -> laravel::Result<TaxSettings> {
    let value: Option<serde_json::Value> = db::query!("SELECT value FROM settings WHERE key = 'tax'")
        .scalar()
        .await?;

    if let Some(settings) = value.and_then(|value| serde_json::from_value(value).ok()) {
        return Ok(settings);
    }

    // Before the tax settings existed, one rate applied to everyone.
    let app = crate::support::settings::get().await?;
    Ok(if app.tax_rate > 0 {
        TaxSettings {
            system: "rates".into(),
            rates: vec![Rate::new("", "", &app.tax_name, app.tax_rate * 10)],
            ..TaxSettings::default()
        }
    } else {
        TaxSettings {
            system: "none".into(),
            ..TaxSettings::default()
        }
    })
}

pub async fn put(settings: &TaxSettings) -> laravel::Result<()> {
    let value = serde_json::to_value(settings)?;

    db::query!(
        "INSERT INTO settings (key, value) VALUES ('tax', {value})
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value"
    )
    .insert()
    .await?;

    Ok(())
}

/// The system and standard rates for a business in `country`, for the settings page to start from.
pub fn preset(country: &str) -> (&'static str, Vec<Rate>) {
    let country = country.to_uppercase();

    if EU_COUNTRIES.contains(&country.as_str()) {
        let rates = EU_VAT_RATES
            .iter()
            .map(|(code, rate)| Rate::new(code, "", "VAT", *rate))
            .collect();
        return ("eu_vat", rates);
    }

    match country.as_str() {
        "IN" => ("india_gst", vec![Rate::new("IN", "", "GST", 18_000)]),
        "CA" => ("rates", canadian_rates()),
        "US" => ("rates", Vec::new()),
        _ => (
            "rates",
            NATIONAL_RATES
                .iter()
                .filter(|(code, ..)| *code == country)
                .map(|(code, name, rate)| Rate::new(code, "", name, *rate))
                .collect(),
        ),
    }
}

/// Every country with a preset, for the settings page to offer when the business's country changes.
pub fn presets() -> std::collections::BTreeMap<&'static str, serde_json::Value> {
    EU_COUNTRIES
        .iter()
        .copied()
        .chain(["IN", "CA", "US"])
        .chain(NATIONAL_RATES.iter().map(|(code, ..)| *code))
        .map(|country| {
            let (system, rates) = preset(country);
            (country, serde_json::json!({ "system": system, "rates": rates }))
        })
        .collect()
}

/// Standard VAT rates, which each country sets for itself.
const EU_VAT_RATES: [(&str, i64); 27] = [
    ("AT", 20_000),
    ("BE", 21_000),
    ("BG", 20_000),
    ("CY", 19_000),
    ("CZ", 21_000),
    ("DE", 19_000),
    ("DK", 25_000),
    ("EE", 24_000),
    ("ES", 21_000),
    ("FI", 25_500),
    ("FR", 20_000),
    ("GR", 24_000),
    ("HR", 25_000),
    ("HU", 27_000),
    ("IE", 23_000),
    ("IT", 22_000),
    ("LT", 21_000),
    ("LU", 17_000),
    ("LV", 21_000),
    ("MT", 18_000),
    ("NL", 21_000),
    ("PL", 23_000),
    ("PT", 23_000),
    ("RO", 21_000),
    ("SE", 25_000),
    ("SI", 22_000),
    ("SK", 23_000),
];

/// GST everywhere, HST in place of it in the Atlantic provinces and Ontario, and the provincial sales taxes.
/// A business registered for none of the provincial taxes deletes their rows.
fn canadian_rates() -> Vec<Rate> {
    let mut rates = vec![Rate::new("CA", "", "GST", 5_000)];
    for province in ["AB", "NT", "NU", "YT"] {
        rates.push(Rate::new("CA", province, "GST", 5_000));
    }
    for (province, rate) in [
        ("ON", 13_000),
        ("NB", 15_000),
        ("NL", 15_000),
        ("NS", 14_000),
        ("PE", 15_000),
    ] {
        rates.push(Rate::new("CA", province, "HST", rate));
    }
    for (province, name, rate) in [
        ("QC", "QST", 9_975),
        ("BC", "PST", 7_000),
        ("MB", "RST", 7_000),
        ("SK", "PST", 6_000),
    ] {
        rates.push(Rate::new("CA", province, "GST", 5_000));
        rates.push(Rate::new("CA", province, name, rate));
    }
    rates
}

/// Countries with one national VAT, GST or consumption tax.
const NATIONAL_RATES: [(&str, &str, i64); 26] = [
    ("GB", "VAT", 20_000),
    ("AU", "GST", 10_000),
    ("NZ", "GST", 15_000),
    ("SG", "GST", 9_000),
    ("JP", "Consumption tax", 10_000),
    ("CH", "VAT", 8_100),
    ("NO", "VAT", 25_000),
    ("IS", "VAT", 24_000),
    ("ZA", "VAT", 15_000),
    ("AE", "VAT", 5_000),
    ("SA", "VAT", 15_000),
    ("BH", "VAT", 10_000),
    ("OM", "VAT", 5_000),
    ("MY", "SST", 8_000),
    ("TH", "VAT", 7_000),
    ("PH", "VAT", 12_000),
    ("KR", "VAT", 10_000),
    ("BD", "VAT", 15_000),
    ("TR", "KDV", 20_000),
    ("IL", "VAT", 18_000),
    ("MX", "IVA", 16_000),
    ("NG", "VAT", 7_500),
    ("KE", "VAT", 16_000),
    ("EG", "VAT", 14_000),
    ("RS", "PDV", 20_000),
    ("UA", "PDV", 20_000),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn eu(oss: bool) -> TaxSettings {
        let (system, rates) = preset("DE");
        TaxSettings {
            system: system.into(),
            country: "DE".into(),
            eu_oss: oss,
            rates,
            ..TaxSettings::default()
        }
    }

    fn customer(country: &str, state: &str, tax_id: Option<&str>) -> Customer {
        Customer {
            country: Some(country.into()),
            state: Some(state.into()),
            tax_id: tax_id.map(Into::into),
            exempt: false,
        }
    }

    fn rates(plan: &Plan) -> Vec<(&str, i64)> {
        plan.lines.iter().map(|line| (line.name.as_str(), line.rate)).collect()
    }

    #[test]
    fn eu_vat_follows_the_customer() {
        assert_eq!(rates(&plan(&eu(false), &customer("DE", "", None))), [("VAT", 19_000)]);
        assert_eq!(rates(&plan(&eu(false), &customer("FR", "", None))), [("VAT", 19_000)]);
        assert_eq!(rates(&plan(&eu(true), &customer("FR", "", None))), [("VAT", 20_000)]);
        assert_eq!(
            rates(&plan(&eu(true), &customer("DE", "", Some("DE123456789")))),
            [("VAT", 19_000)]
        );

        let business = plan(&eu(true), &customer("FR", "", Some("FR12345678901")));
        assert!(business.lines.is_empty());
        assert!(business.note.is_some_and(|note| note.starts_with("Reverse charge")));

        let greek = plan(&eu(true), &customer("GR", "", Some("EL123456789")));
        assert!(greek.lines.is_empty(), "Greek VAT numbers start with EL");

        let abroad = plan(&eu(true), &customer("US", "CA", None));
        assert!(abroad.lines.is_empty());
        assert!(abroad.note.is_some());
    }

    #[test]
    fn a_vat_number_from_another_country_does_not_reverse_the_charge() {
        assert_eq!(
            rates(&plan(&eu(true), &customer("FR", "", Some("IT12345678901")))),
            [("VAT", 20_000)]
        );
    }

    #[test]
    fn canada_charges_by_province() {
        let (system, rates_table) = preset("CA");
        let settings = TaxSettings {
            system: system.into(),
            country: "CA".into(),
            rates: rates_table,
            ..TaxSettings::default()
        };

        assert_eq!(
            rates(&plan(&settings, &customer("CA", "QC", None))),
            [("GST", 5_000), ("QST", 9_975)]
        );
        assert_eq!(rates(&plan(&settings, &customer("CA", "ON", None))), [("HST", 13_000)]);
        assert_eq!(rates(&plan(&settings, &customer("CA", "AB", None))), [("GST", 5_000)]);
        assert_eq!(rates(&plan(&settings, &customer("CA", "", None))), [("GST", 5_000)]);
        assert!(plan(&settings, &customer("US", "NY", None)).lines.is_empty());
    }

    #[test]
    fn india_splits_gst_within_a_state() {
        let (system, rates_table) = preset("IN");
        let mut settings = TaxSettings {
            system: system.into(),
            country: "IN".into(),
            state: "MH".into(),
            rates: rates_table,
            ..TaxSettings::default()
        };

        assert_eq!(
            rates(&plan(&settings, &customer("IN", "MH", None))),
            [("CGST", 9_000), ("SGST", 9_000)]
        );
        assert_eq!(rates(&plan(&settings, &customer("IN", "KA", None))), [("IGST", 18_000)]);
        let export = plan(&settings, &customer("GB", "", None));
        assert!(export.lines.is_empty() && export.note.is_some());

        settings.state = "CH".into();
        assert_eq!(
            rates(&plan(&settings, &customer("IN", "CH", None))),
            [("CGST", 9_000), ("UTGST", 9_000)]
        );
    }

    #[test]
    fn national_rates_apply_at_home_and_everywhere_rates_apply_to_all() {
        let (system, rates_table) = preset("AU");
        let mut settings = TaxSettings {
            system: system.into(),
            country: "AU".into(),
            rates: rates_table,
            ..TaxSettings::default()
        };
        assert_eq!(rates(&plan(&settings, &customer("AU", "NSW", None))), [("GST", 10_000)]);
        assert_eq!(rates(&plan(&settings, &Customer::default())), [("GST", 10_000)]);
        assert!(plan(&settings, &customer("NZ", "", None)).lines.is_empty());

        settings.rates = vec![Rate::new("", "", "Tax", 7_500)];
        assert_eq!(rates(&plan(&settings, &customer("NZ", "", None))), [("Tax", 7_500)]);
    }

    #[test]
    fn exempt_customers_pay_no_tax() {
        let exempt = Customer {
            exempt: true,
            ..customer("DE", "", None)
        };
        let plan = plan(&eu(false), &exempt);
        assert!(plan.lines.is_empty());
        assert_eq!(plan.note, Some("Tax exempt customer."));
    }

    #[test]
    fn amounts_round_per_tax_and_can_be_included_in_prices() {
        let quebec = [line("GST", 5_000), line("QST", 9_975)];
        let added = totals(&quebec, 10_000, 10_000, false);
        assert_eq!(
            added.lines.iter().map(|line| line.amount).collect::<Vec<_>>(),
            [500, 998]
        );
        assert_eq!(added.total, 11_498);

        let included = totals(&[line("VAT", 21_000)], 12_100, 12_100, true);
        assert_eq!(included.tax, 2_100);
        assert_eq!(included.total, 12_100);
    }
}
