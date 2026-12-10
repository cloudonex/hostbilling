use std::collections::BTreeMap;

use laravel::db;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::support::catalog::{self, Price, Product, ProductOption, Tld};
use crate::support::cycle;
use crate::support::i18n;
use crate::support::tax;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CartItem {
    Product {
        key: String,
        product_id: i64,
        cycle: String,
        #[serde(default)]
        options: BTreeMap<String, String>,
        #[serde(default)]
        domain: Option<String>,
        #[serde(default = "one")]
        quantity: i32,
        /// Answers to the product's custom fields, by field key.
        #[serde(default)]
        fields: BTreeMap<String, String>,
    },
    Domain {
        key: String,
        name: String,
        mode: String,
        years: i32,
        #[serde(default)]
        for_key: Option<String>,
        #[serde(default)]
        epp_code: Option<String>,
    },
}

fn one() -> i32 {
    1
}

impl CartItem {
    pub fn key(&self) -> &str {
        match self {
            Self::Product { key, .. } | Self::Domain { key, .. } => key,
        }
    }
}

#[derive(Clone, Debug, db::FromRow)]
pub struct Cart {
    pub id: Uuid,
    pub user_id: Option<i64>,
    #[db(json)]
    pub items: Vec<CartItem>,
    pub coupon_code: Option<String>,
    pub affiliate_id: Option<i64>,
    pub completed_at: Option<Timestamp>,
}

#[derive(Clone, Debug, Serialize)]
pub struct OptionLine {
    pub option_id: i64,
    pub name: String,
    pub value: String,
    pub label: String,
    pub amount: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Line {
    pub key: String,
    pub kind: &'static str,
    pub product_id: Option<i64>,
    pub title: String,
    pub subtitle: Option<String>,
    pub cycle: String,
    pub cycle_label: String,
    pub months: i32,
    pub years: i32,
    pub options: Vec<OptionLine>,
    pub amount: i64,
    pub setup_fee: i64,
    pub recurring: i64,
    pub list_amount: Option<i64>,
    pub per_month: i64,
    pub discount: i64,
    pub recurring_discount: i64,
    pub domain: Option<String>,
    pub domain_mode: Option<String>,
    pub for_key: Option<String>,
    pub epp_code: Option<String>,
    pub free: bool,
    pub quantity: i32,
    /// The customer's answers to the product's custom fields, in the product's order.
    pub answers: Vec<catalog::Answer>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Priced {
    pub lines: Vec<Line>,
    pub subtotal: i64,
    pub savings: i64,
    pub discount: i64,
    /// Each tax with its amount.
    pub taxes: Vec<tax::Line>,
    pub tax: i64,
    pub tax_note: Option<&'static str>,
    pub tax_inclusive: bool,
    pub total: i64,
    pub coupon: Option<String>,
    pub coupon_error: Option<String>,
}

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Coupon {
    pub id: i64,
    pub uuid: Uuid,
    pub code: String,
    pub kind: String,
    pub value: i64,
    #[db(json)]
    pub product_ids: Vec<i64>,
    #[db(json)]
    pub cycles: Vec<String>,
    pub recurring: bool,
    pub new_clients_only: bool,
    pub max_uses: Option<i32>,
    pub uses: i32,
    pub starts_at: Option<Date>,
    pub expires_at: Option<Date>,
    pub active: bool,
}

pub async fn find(id: &Uuid) -> laravel::Result<Option<Cart>> {
    db::query!("SELECT id, user_id, items, coupon_code, affiliate_id, completed_at FROM carts WHERE id = {id}")
        .select_one_as()
        .await
}

pub async fn create(user_id: Option<i64>, affiliate_id: Option<i64>) -> laravel::Result<Cart> {
    let id = laravel::str::uuid();

    db::query!("INSERT INTO carts (id, user_id, affiliate_id) VALUES ({id}, {user_id}, {affiliate_id})")
        .insert()
        .await?;

    Ok(Cart {
        id,
        user_id,
        items: Vec::new(),
        coupon_code: None,
        affiliate_id,
        completed_at: None,
    })
}

pub async fn save(cart: &Cart) -> laravel::Result<()> {
    let items = serde_json::to_value(&cart.items)?;

    db::query!(
        "UPDATE carts SET items = {items}, coupon_code = {cart.coupon_code}, user_id = {cart.user_id},
            updated_at = now() WHERE id = {cart.id}"
    )
    .update()
    .await?;

    Ok(())
}

pub fn new_key() -> String {
    laravel::str::ulid().to_string().to_lowercase()
}

pub async fn find_coupon(code: &str) -> laravel::Result<Option<Coupon>> {
    let code = code.trim().to_uppercase();

    db::query!("SELECT * FROM coupons WHERE upper(code) = {code}")
        .select_one_as()
        .await
}

/// Why a coupon can't be used right now, if it can't...
pub async fn coupon_problem(coupon: &Coupon, user_id: Option<i64>) -> laravel::Result<Option<String>> {
    let today = laravel::time::today();

    if !coupon.active {
        return Ok(Some(i18n::t("This coupon is no longer active.")));
    }
    if coupon.starts_at.is_some_and(|starts| starts > today) {
        return Ok(Some(i18n::t("This coupon isn't valid yet.")));
    }
    if coupon.expires_at.is_some_and(|expires| expires < today) {
        return Ok(Some(i18n::t("This coupon has expired.")));
    }
    if coupon.max_uses.is_some_and(|max| coupon.uses >= max) {
        return Ok(Some(i18n::t("This coupon has reached its usage limit.")));
    }
    if coupon.new_clients_only
        && let Some(user_id) = user_id
    {
        let orders: i64 = db::query!("SELECT COUNT(*) FROM orders WHERE user_id = {user_id} AND status <> 'cancelled'")
            .scalar()
            .await?
            .unwrap_or(0);

        if orders > 0 {
            return Ok(Some(i18n::t("This coupon is for new customers only.")));
        }
    }

    Ok(None)
}

pub struct Catalog {
    pub products: Vec<Product>,
    pub prices: Vec<Price>,
    pub options: Vec<ProductOption>,
    pub tlds: Vec<Tld>,
}

impl Catalog {
    pub async fn for_items(items: &[CartItem]) -> laravel::Result<Self> {
        let ids: Vec<i64> = items
            .iter()
            .filter_map(|item| match item {
                CartItem::Product { product_id, .. } => Some(*product_id),
                CartItem::Domain { .. } => None,
            })
            .collect();

        let products = if ids.is_empty() {
            Vec::new()
        } else {
            let mut products: Vec<Product> = db::query!("SELECT * FROM products WHERE id IN ({...ids})")
                .select_as()
                .await?;
            // Cart lines, and the orders and invoices made from them, carry the shopper's language.
            products.iter_mut().for_each(Product::localize);
            products
        };

        Ok(Self {
            products,
            prices: catalog::prices(&ids).await?,
            options: catalog::options(&ids).await?,
            tlds: catalog::tlds().await?,
        })
    }

    pub fn product(&self, id: i64) -> Option<&Product> {
        self.products.iter().find(|product| product.id == id)
    }

    pub fn price(&self, product_id: i64, cycle: &str) -> Option<&Price> {
        self.prices
            .iter()
            .find(|price| price.product_id == product_id && price.cycle == cycle)
    }
}

/// What the cart comes to for a customer; their location decides the taxes.
pub async fn price(cart: &Cart, customer: &tax::Customer) -> laravel::Result<Priced> {
    let tax_plan = tax::plan(&tax::settings().await?, customer);
    let catalog = Catalog::for_items(&cart.items).await?;
    let mut lines = Vec::new();

    for item in &cart.items {
        match item {
            CartItem::Product {
                key,
                product_id,
                cycle,
                options,
                domain,
                quantity,
                fields,
            } => {
                if let Some(line) = product_line(
                    &catalog,
                    key,
                    *product_id,
                    cycle,
                    options,
                    domain.as_deref(),
                    *quantity,
                    fields,
                ) {
                    lines.push(line);
                }
            }
            CartItem::Domain {
                key,
                name,
                mode,
                years,
                for_key,
                epp_code,
            } => {
                if let Some(line) = domain_line(&catalog, &lines, key, name, mode, *years, for_key, epp_code) {
                    lines.push(line);
                }
            }
        }
    }

    let mut coupon_error = None;
    let mut coupon_code = None;

    if let Some(code) = cart.coupon_code.as_deref() {
        match find_coupon(code).await? {
            None => coupon_error = Some(i18n::t("We couldn't find that coupon code.")),
            Some(coupon) => match coupon_problem(&coupon, cart.user_id).await? {
                Some(problem) => coupon_error = Some(problem),
                None => {
                    if apply_coupon(&coupon, &mut lines) {
                        coupon_code = Some(coupon.code.clone());
                    } else {
                        coupon_error = Some(i18n::t("This coupon doesn't apply to the items in your cart."));
                    }
                }
            },
        }
    }

    Ok(totals(lines, coupon_code, coupon_error, tax_plan))
}

#[allow(clippy::too_many_arguments)]
fn product_line(
    catalog: &Catalog,
    key: &str,
    product_id: i64,
    cycle: &str,
    chosen: &BTreeMap<String, String>,
    domain: Option<&str>,
    quantity: i32,
    fields: &BTreeMap<String, String>,
) -> Option<Line> {
    let product = catalog.product(product_id)?;
    let price = catalog
        .price(product_id, cycle)
        .or_else(|| catalog.prices.iter().find(|price| price.product_id == product_id))?;
    let months = cycle::months(&price.cycle).unwrap_or(1);
    let recurring = cycle::is_recurring(&price.cycle);
    let quantity = quantity.clamp(1, product.quantity_limit().max(1));
    let units = i64::from(quantity);
    // Option prices are per month on recurring plans, and a single charge on one-time purchases.
    let option_months = i64::from(months.max(1));
    let answers = product
        .custom_fields
        .iter()
        .filter_map(|field| {
            let value = fields
                .get(&field.key)
                .map(|value| value.trim())
                .filter(|value| !value.is_empty() && *value != "no")?;
            Some(catalog::Answer {
                label: field.label.clone(),
                value: if field.kind == "checkbox" {
                    "Yes".into()
                } else {
                    value.to_owned()
                },
            })
        })
        .collect();

    let options: Vec<OptionLine> = catalog
        .options
        .iter()
        .filter(|option| option.product_id == product_id)
        .filter_map(|option| {
            let selected = chosen.get(&option.id.to_string());
            let choice = match option.kind.as_str() {
                "checkbox" => selected.filter(|value| *value == "yes").and(option.choices.first()),
                _ => selected
                    .and_then(|value| option.choices.iter().find(|choice| &choice.value == value))
                    .or_else(|| option.choices.first()),
            }?;

            Some(OptionLine {
                option_id: option.id,
                name: option.name.clone(),
                value: choice.value.clone(),
                label: choice.label.clone(),
                amount: choice.monthly * option_months,
            })
        })
        .collect();

    let options_total: i64 = options.iter().map(|option| option.amount).sum();
    let amount = (price.price + options_total) * units;
    let renewal = if recurring {
        (price.renew_price + options_total) * units
    } else {
        0
    };

    Some(Line {
        key: key.to_owned(),
        kind: "product",
        product_id: Some(product.id),
        title: product.name.clone(),
        subtitle: domain.map(str::to_owned),
        cycle: price.cycle.clone(),
        cycle_label: cycle::label(&price.cycle),
        months,
        years: 0,
        options,
        amount,
        setup_fee: price.setup_fee * units,
        recurring: renewal,
        list_amount: price.list_price.map(|list| (list + options_total) * units),
        per_month: amount / i64::from(months.max(1)),
        discount: 0,
        recurring_discount: 0,
        domain: domain.map(str::to_owned),
        domain_mode: None,
        for_key: None,
        epp_code: None,
        free: false,
        quantity,
        answers,
    })
}

#[allow(clippy::too_many_arguments)]
fn domain_line(
    catalog: &Catalog,
    lines: &[Line],
    key: &str,
    name: &str,
    mode: &str,
    years: i32,
    for_key: &Option<String>,
    epp_code: &Option<String>,
) -> Option<Line> {
    let (_, tld) = catalog::split_domain(name, &catalog.tlds)?;
    let years = if mode == "transfer" { 1 } else { years.clamp(1, 10) };
    let bundled_free = for_key.as_ref().is_some_and(|for_key| {
        lines.iter().any(|line| {
            &line.key == for_key
                && line.months >= 12
                && line
                    .product_id
                    .and_then(|id| catalog.product(id))
                    .is_some_and(|product| product.free_domain)
        })
    }) && mode == "register";

    let unit = if mode == "transfer" {
        tld.transfer_price
    } else {
        tld.register_price
    };
    let amount = if bundled_free {
        unit * i64::from(years - 1)
    } else {
        unit * i64::from(years)
    };

    Some(Line {
        key: key.to_owned(),
        kind: "domain",
        product_id: None,
        title: name.to_owned(),
        subtitle: Some(if mode == "transfer" {
            i18n::t("Domain transfer")
        } else {
            i18n::t("Domain registration")
        }),
        cycle: "annually".into(),
        cycle_label: if years == 1 {
            i18n::t("1 year")
        } else {
            i18n::t_with(":count years", &[("count", &years)])
        },
        months: years * 12,
        years,
        options: Vec::new(),
        amount,
        setup_fee: 0,
        recurring: tld.renew_price,
        list_amount: bundled_free.then_some(unit * i64::from(years)),
        per_month: amount / i64::from(years * 12),
        discount: 0,
        recurring_discount: 0,
        domain: Some(name.to_owned()),
        domain_mode: Some(mode.to_owned()),
        for_key: for_key.clone(),
        epp_code: epp_code.clone(),
        free: bundled_free,
        quantity: 1,
        answers: Vec::new(),
    })
}

fn apply_coupon(coupon: &Coupon, lines: &mut [Line]) -> bool {
    let mut remaining_fixed = coupon.value;
    let mut applied = false;

    for line in lines.iter_mut() {
        let Some(product_id) = line.product_id else {
            continue;
        };
        if !coupon.product_ids.is_empty() && !coupon.product_ids.contains(&product_id) {
            continue;
        }
        if !coupon.cycles.is_empty() && !coupon.cycles.contains(&line.cycle) {
            continue;
        }

        let (discount, recurring_discount) = if coupon.kind == "percent" {
            let bps = coupon.value.clamp(0, 10_000);
            (line.amount * bps / 10_000, line.recurring * bps / 10_000)
        } else {
            let discount = remaining_fixed.min(line.amount);
            remaining_fixed -= discount;
            (discount, coupon.value.min(line.recurring))
        };

        line.discount = discount;
        line.recurring_discount = if coupon.recurring { recurring_discount } else { 0 };
        applied = true;
    }

    applied
}

fn totals(lines: Vec<Line>, coupon: Option<String>, coupon_error: Option<String>, tax_plan: tax::Plan) -> Priced {
    let subtotal: i64 = lines.iter().map(|line| line.amount + line.setup_fee).sum();
    let savings: i64 = lines
        .iter()
        .map(|line| line.list_amount.map_or(0, |list| (list - line.amount).max(0)))
        .sum();
    let discount: i64 = lines.iter().map(|line| line.discount).sum();
    let net = subtotal - discount;
    let taxed = tax::totals(&tax_plan.lines, net, net, tax_plan.inclusive);

    Priced {
        lines,
        subtotal,
        savings,
        discount,
        taxes: taxed.lines,
        tax: taxed.tax,
        tax_note: tax_plan.note,
        tax_inclusive: tax_plan.inclusive,
        total: taxed.total,
        coupon,
        coupon_error,
    }
}
