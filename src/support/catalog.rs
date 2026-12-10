use laravel::db;
use laravel::str::Uuid;

use crate::support::content::Version;
use crate::support::i18n::{self, tk};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Group {
    pub id: i64,
    pub uuid: Uuid,
    pub name: String,
    pub slug: String,
    pub headline: Option<String>,
    pub description: Option<String>,
    pub sort: i32,
    pub hidden: bool,
    /// `hosting` groups live at `/hosting/{slug}`, others (services, apps) at `/store/{slug}`.
    pub storefront: String,
    /// Other languages' name, headline and description; see `support::content`.
    #[db(json)]
    pub translations: serde_json::Value,
}

impl Group {
    /// Shows the group in the visitor's language where it has been translated.
    pub fn localize(&mut self) {
        let translations = std::mem::take(&mut self.translations);
        let version = Version::current(&translations);
        version.set(&mut self.name, "name");
        version.set_option(&mut self.headline, "headline");
        version.set_option(&mut self.description, "description");
        self.translations = translations;
    }

    pub fn url(&self) -> String {
        let base = if self.storefront == "hosting" {
            "hosting"
        } else {
            "store"
        };
        format!("/{base}/{}", self.slug)
    }
}

/// Product kinds, their labels (translate with `i18n::t`), and whether each is hosting (needs a server, usually a domain).
pub const KINDS: &[(&str, &str, bool)] = &[
    ("shared", tk("Shared hosting"), true),
    ("wordpress", tk("WordPress hosting"), true),
    ("reseller", tk("Reseller hosting"), true),
    ("vps", tk("VPS"), true),
    ("cloud", tk("Cloud server"), true),
    ("dedicated", tk("Dedicated server"), true),
    ("email", tk("Email hosting"), true),
    ("ssl", tk("SSL certificate"), false),
    ("service", tk("Service"), false),
    ("license", tk("Software licence"), false),
    ("download", tk("Digital download"), false),
    ("addon", tk("Add-on"), false),
    ("other", tk("Other"), false),
];

pub fn is_hosting_kind(kind: &str) -> bool {
    KINDS.iter().any(|(name, _, hosting)| *name == kind && *hosting)
}

/// How a paid order reaches the customer.
pub const DELIVERIES: &[&str] = &["manual", "instant", "license"];

/// A question asked at checkout, such as a project brief or the site to work on.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CustomField {
    pub key: String,
    pub label: String,
    /// `text`, `textarea`, `url`, `email`, `select` or `checkbox`.
    pub kind: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub hint: Option<String>,
    #[serde(default)]
    pub choices: Vec<String>,
}

/// A customer's answer to a custom field, kept on the service.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Answer {
    pub label: String,
    pub value: String,
}

impl CustomField {
    /// Checks one answer, returning the value to keep or a message for the customer.
    pub fn check(&self, value: Option<&str>) -> Result<Option<String>, String> {
        let value = value.map(str::trim).filter(|value| !value.is_empty() && *value != "no");

        let Some(value) = value else {
            return if self.required {
                Err(i18n::t_with("Answer \":label\".", &[("label", &self.label)]))
            } else {
                Ok(None)
            };
        };
        if value.chars().count() > 5000 {
            return Err(i18n::t_with("\":label\" is too long.", &[("label", &self.label)]));
        }

        match self.kind.as_str() {
            "select" if !self.choices.iter().any(|choice| choice == value) => Err(i18n::t_with(
                "Choose one of the options for \":label\".",
                &[("label", &self.label)],
            )),
            "url" if !(value.starts_with("https://") || value.starts_with("http://")) => Err(i18n::t_with(
                "Enter a full web address for \":label\", starting with https://.",
                &[("label", &self.label)],
            )),
            "email" if !value.contains('@') => Err(i18n::t_with(
                "Enter an email address for \":label\".",
                &[("label", &self.label)],
            )),
            "checkbox" => Ok(Some("Yes".into())),
            _ => Ok(Some(value.to_owned())),
        }
    }
}

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Product {
    pub id: i64,
    pub uuid: Uuid,
    pub group_id: i64,
    pub kind: String,
    pub name: String,
    pub slug: String,
    pub tagline: Option<String>,
    pub description: Option<String>,
    #[db(json)]
    pub features: Vec<String>,
    pub badge: Option<String>,
    pub module: String,
    #[db(json)]
    pub module_config: serde_json::Value,
    pub server_id: Option<i64>,
    pub auto_setup: bool,
    pub requires_domain: bool,
    pub free_domain: bool,
    pub stock: Option<i32>,
    pub hidden: bool,
    pub sort: i32,
    pub welcome_email: Option<String>,
    pub delivery: String,
    pub delivery_note: Option<String>,
    pub download_url: Option<String>,
    pub download_media_id: Option<i64>,
    pub allow_quantity: bool,
    pub max_quantity: Option<i32>,
    #[db(json)]
    pub custom_fields: Vec<CustomField>,
    /// Other languages' text; see `support::content`.
    #[db(json)]
    pub translations: serde_json::Value,
}

impl Product {
    /// Shows the product in the visitor's language where it has been translated.
    pub fn localize(&mut self) {
        self.localize_to(&i18n::current());
    }

    pub fn localize_to(&mut self, locale: &str) {
        let translations = std::mem::take(&mut self.translations);
        let version = Version::of(&translations, locale);
        version.set(&mut self.name, "name");
        version.set_option(&mut self.tagline, "tagline");
        version.set_option(&mut self.description, "description");
        if let Some(features) = version.list("features") {
            self.features = features;
        }
        version.set_option(&mut self.badge, "badge");
        version.set_option(&mut self.delivery_note, "delivery_note");
        version.set_option(&mut self.welcome_email, "welcome_email");
        if let Some(questions) = version.value("fields").and_then(serde_json::Value::as_object) {
            for field in &mut self.custom_fields {
                let Some(question) = questions.get(&field.key) else {
                    continue;
                };
                if let Some(label) = question.get("label").and_then(serde_json::Value::as_str) {
                    field.label = label.to_owned();
                }
                if let Some(hint) = question.get("hint").and_then(serde_json::Value::as_str) {
                    field.hint = Some(hint.to_owned());
                }
            }
        }
        self.translations = translations;
    }

    pub fn has_download(&self) -> bool {
        self.download_media_id.is_some() || self.download_url.is_some()
    }

    pub fn is_hosting(&self) -> bool {
        is_hosting_kind(&self.kind)
    }

    /// How many a customer may order at once: the quantity limit, capped by stock.
    pub fn quantity_limit(&self) -> i32 {
        let limit = if self.allow_quantity {
            self.max_quantity.unwrap_or(100).clamp(1, 1000)
        } else {
            1
        };

        match self.stock {
            Some(stock) => limit.min(stock.max(0)),
            None => limit,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
pub struct Price {
    pub product_id: i64,
    pub cycle: String,
    pub price: i64,
    pub renew_price: i64,
    pub setup_fee: i64,
    pub list_price: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Choice {
    pub label: String,
    pub value: String,
    /// Added to the monthly price, in cents.
    #[serde(default)]
    pub monthly: i64,
}

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct ProductOption {
    pub id: i64,
    pub product_id: i64,
    pub name: String,
    pub kind: String,
    #[db(json)]
    pub choices: Vec<Choice>,
    pub required: bool,
    pub sort: i32,
}

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Tld {
    pub id: i64,
    pub uuid: Uuid,
    pub tld: String,
    pub register_price: i64,
    pub transfer_price: i64,
    pub renew_price: i64,
    pub registrar: String,
    pub epp_required: bool,
    pub featured: bool,
    pub enabled: bool,
    pub sort: i32,
}

pub async fn product(id: i64) -> laravel::Result<Option<Product>> {
    db::query!("SELECT * FROM products WHERE id = {id}")
        .select_one_as()
        .await
}

pub async fn product_by_slug(slug: &str) -> laravel::Result<Option<Product>> {
    db::query!("SELECT * FROM products WHERE slug = {slug}")
        .select_one_as()
        .await
}

pub async fn prices(product_ids: &[i64]) -> laravel::Result<Vec<Price>> {
    if product_ids.is_empty() {
        return Ok(Vec::new());
    }

    db::query!(
        "SELECT product_id, cycle, price, renew_price, setup_fee, list_price FROM product_prices
         WHERE product_id IN ({...product_ids})
         ORDER BY product_id, CASE cycle WHEN 'monthly' THEN 1 WHEN 'quarterly' THEN 3 WHEN 'semiannually' THEN 6
             WHEN 'annually' THEN 12 WHEN 'biennially' THEN 24 WHEN 'triennially' THEN 36
             WHEN 'quadrennially' THEN 48 ELSE 99 END"
    )
    .select_as()
    .await
}

pub async fn options(product_ids: &[i64]) -> laravel::Result<Vec<ProductOption>> {
    if product_ids.is_empty() {
        return Ok(Vec::new());
    }

    db::query!("SELECT * FROM product_options WHERE product_id IN ({...product_ids}) ORDER BY sort, id")
        .select_as()
        .await
}

pub async fn tlds() -> laravel::Result<Vec<Tld>> {
    db::query!("SELECT * FROM tlds WHERE enabled ORDER BY sort, tld")
        .select_as()
        .await
}

/// Splits `example.co.uk` into `example` and `.co.uk` against the TLDs on sale...
pub fn split_domain<'a>(name: &'a str, tlds: &'a [Tld]) -> Option<(&'a str, &'a Tld)> {
    tlds.iter()
        .filter(|tld| name.ends_with(&tld.tld) && name.len() > tld.tld.len())
        .max_by_key(|tld| tld.tld.len())
        .map(|tld| (&name[..name.len() - tld.tld.len()], tld))
}

pub fn normalize_domain(input: &str) -> String {
    let lowered = input.trim().to_lowercase();
    let without_scheme = lowered
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.");

    without_scheme.split('/').next().unwrap_or_default().to_owned()
}

pub fn is_valid_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= 63
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

#[derive(Clone, Debug, Serialize)]
pub struct Card {
    pub id: i64,
    pub group_id: i64,
    pub kind: String,
    pub name: String,
    pub slug: String,
    pub tagline: Option<String>,
    /// The description as safe HTML (written in markdown).
    pub description: Option<String>,
    pub features: Vec<String>,
    pub badge: Option<String>,
    pub free_domain: bool,
    pub hosting: bool,
    pub stock: Option<i32>,
    pub prices: Vec<Price>,
}

pub async fn cards(filter_group: Option<i64>) -> laravel::Result<Vec<Card>> {
    let products: Vec<Product> = db::query!(
        "SELECT * FROM products WHERE NOT hidden AND ({filter_group}::bigint IS NULL OR group_id = {filter_group})
         ORDER BY sort, id"
    )
    .select_as()
    .await?;
    let mut products: Vec<Product> = products;
    products.iter_mut().for_each(Product::localize);
    let ids: Vec<i64> = products.iter().map(|product| product.id).collect();
    let prices = prices(&ids).await?;

    Ok(products
        .into_iter()
        .map(|product| Card {
            prices: prices
                .iter()
                .filter(|price| price.product_id == product.id)
                .cloned()
                .collect(),
            id: product.id,
            group_id: product.group_id,
            kind: product.kind.clone(),
            name: product.name,
            slug: product.slug,
            tagline: product.tagline,
            description: crate::support::markdown::to_html_option(product.description.as_deref()),
            features: product.features,
            badge: product.badge,
            free_domain: product.free_domain,
            hosting: is_hosting_kind(&product.kind),
            stock: product.stock,
        })
        .collect())
}

/// The storefront's groups, in the visitor's language.
pub async fn visible_groups() -> laravel::Result<Vec<Group>> {
    let mut groups: Vec<Group> = db::query!(
        "SELECT id, uuid, name, slug, headline, description, sort, hidden, storefront, translations
         FROM product_groups WHERE NOT hidden ORDER BY sort, id"
    )
    .select_as()
    .await?;
    groups.iter_mut().for_each(Group::localize);

    Ok(groups)
}
