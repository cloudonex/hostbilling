use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::cart::Coupon;
use crate::actions::{activity, licenses};
use crate::services::modules;
use crate::support::catalog::{self, Choice, Group, Product};
use crate::support::cycle;
use crate::support::i18n;
use crate::support::{content, keys};

#[derive(Serialize, db::FromRow)]
struct ProductRow {
    id: i64,
    uuid: Uuid,
    group_id: i64,
    group_name: String,
    kind: String,
    name: String,
    slug: String,
    module: String,
    hidden: bool,
    sort: i32,
    active_services: i64,
    from_price: Option<i64>,
    one_time: Option<bool>,
}

pub async fn products() -> laravel::Result<Page> {
    let groups = db::query!(
        "SELECT id, uuid, name, slug, headline, description, sort, hidden, storefront, translations FROM product_groups ORDER BY sort, id"
    )
    .select_as::<Group>()
    .await?;
    let products = db::query!(
        "SELECT p.id, p.uuid, p.group_id, g.name AS group_name, p.kind, p.name, p.slug, p.module, p.hidden, p.sort,
            (SELECT COUNT(*) FROM services s WHERE s.product_id = p.id AND s.status = 'active') AS active_services,
            (SELECT MIN(price / CASE cycle WHEN 'monthly' THEN 1 WHEN 'quarterly' THEN 3 WHEN 'semiannually' THEN 6
                WHEN 'annually' THEN 12 WHEN 'biennially' THEN 24 WHEN 'triennially' THEN 36
                WHEN 'quadrennially' THEN 48 ELSE 1 END)
             FROM product_prices pp WHERE pp.product_id = p.id) AS from_price,
            (SELECT bool_and(cycle = 'onetime') FROM product_prices pp WHERE pp.product_id = p.id) AS one_time
         FROM products p JOIN product_groups g ON g.id = p.group_id ORDER BY g.sort, p.sort, p.id"
    )
    .select_as::<ProductRow>()
    .await?;

    let content_languages = content::language_options().await?;

    Ok(inertia::render(
        "Admin/Catalog/Products",
        props! { groups, products, content_languages },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct GroupForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(255))]
    pub slug: String,
    #[validate(max_length(255))]
    pub headline: Option<String>,
    pub description: Option<String>,
    pub sort: i32,
    pub hidden: bool,
    #[validate(required, one_of("hosting", "store"))]
    pub storefront: String,
    /// Other languages' name, headline and description.
    #[serde(default)]
    pub translations: serde_json::Value,
}

pub async fn store_group(Valid(form): Valid<GroupForm>) -> laravel::Result<Redirect> {
    let slug = slugify(&form.slug);
    let translations = content::clean(&form.translations, &serde_json::Value::Null, content::GROUP)?;

    db::query!(
        "INSERT INTO product_groups (name, slug, headline, description, sort, hidden, storefront, translations)
         VALUES ({form.name}, {slug}, {form.headline}, {form.description}, {form.sort}, {form.hidden}, {form.storefront},
            {translations})"
    )
    .insert()
    .await
    .map_err(unique_slug)?;

    Ok(Redirect::to("/admin/products"))
}

pub async fn update_group(Params(key): Params<Uuid>, Valid(form): Valid<GroupForm>) -> laravel::Result<Redirect> {
    let id = keys::group(key).await?;
    let slug = slugify(&form.slug);
    let saved = content::saved("product_groups", id).await?;
    let translations = content::clean(&form.translations, &saved, content::GROUP)?;

    db::query!(
        "UPDATE product_groups SET name = {form.name}, slug = {slug}, headline = {form.headline},
            description = {form.description}, sort = {form.sort}, hidden = {form.hidden},
            storefront = {form.storefront}, translations = {translations}, updated_at = now()
         WHERE id = {id}"
    )
    .update()
    .await
    .map_err(unique_slug)?;

    Ok(Redirect::to("/admin/products"))
}

pub async fn destroy_group(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::group(key).await?;
    let in_use: i64 = db::query!("SELECT COUNT(*) FROM products WHERE group_id = {id}")
        .scalar()
        .await?
        .unwrap_or(0);

    if in_use > 0 {
        inertia::flash("error", i18n::t("Move or delete this group's products first."))?;
    } else {
        db::query!("DELETE FROM product_groups WHERE id = {id}")
            .delete()
            .await?;
    }

    Ok(Redirect::to("/admin/products"))
}

pub async fn create_product() -> laravel::Result<Page> {
    product_form(None).await
}

pub async fn edit_product(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::product(key).await?;
    let product = catalog::product(id).await?.or_abort(404)?;

    product_form(Some(product)).await
}

async fn product_form(product: Option<Product>) -> laravel::Result<Page> {
    let groups = db::query!(
        "SELECT id, uuid, name, slug, headline, description, sort, hidden, storefront, translations FROM product_groups ORDER BY sort, id"
    )
    .select_as::<Group>()
    .await?;
    let ids: Vec<i64> = product.iter().map(|product| product.id).collect();
    let prices = catalog::prices(&ids).await?;
    let options = catalog::options(&ids).await?;
    let servers = super::servers::options().await?;
    let modules = modules::list();
    let cycles: Vec<(&str, String)> = cycle::all()
        .into_iter()
        .map(|name| (name, cycle::label(name)))
        .collect();
    let kinds: Vec<serde_json::Value> = catalog::KINDS
        .iter()
        .map(|(value, label, hosting)| serde_json::json!({ "value": value, "label": i18n::t(label), "hosting": hosting }))
        .collect();
    let download_file = match product.as_ref().and_then(|product| product.download_media_id) {
        Some(id) => crate::actions::media::find(id).await?,
        None => None,
    };
    let content_languages = content::language_options().await?;
    let license_stock = match &product {
        Some(product) => licenses::available(product.id).await?,
        None => 0,
    };

    Ok(inertia::render(
        "Admin/Catalog/ProductForm",
        props! { product, prices, options, groups, servers, modules, cycles, kinds, license_stock, download_file, content_languages },
    ))
}

#[laravel::input]
pub struct PriceInput {
    #[validate(required)]
    pub cycle: String,
    #[validate(min_value(0))]
    pub price: i64,
    #[validate(min_value(0))]
    pub renew_price: i64,
    #[validate(min_value(0))]
    pub setup_fee: i64,
    pub list_price: Option<i64>,
}

#[laravel::input]
pub struct ChoiceInput {
    #[validate(required, max_length(255))]
    pub label: String,
    #[validate(required, max_length(100))]
    pub value: String,
    #[serde(default)]
    pub monthly: i64,
}

#[laravel::input]
pub struct OptionInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, one_of("select", "checkbox"))]
    pub kind: String,
    #[validate(min_items(1), max_items(50))]
    pub choices: Vec<ChoiceInput>,
    #[serde(default)]
    pub required: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProductForm {
    #[validate(required)]
    pub group_id: i64,
    #[validate(required, max_length(30))]
    pub kind: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(255))]
    pub slug: String,
    #[validate(max_length(255))]
    pub tagline: Option<String>,
    pub description: Option<String>,
    #[validate(max_items(40))]
    pub features: Vec<String>,
    #[validate(max_length(60))]
    pub badge: Option<String>,
    #[validate(required, max_length(40))]
    pub module: String,
    #[validate(max_length(255))]
    pub module_package: Option<String>,
    pub server_id: Option<i64>,
    pub auto_setup: bool,
    pub requires_domain: bool,
    pub free_domain: bool,
    pub stock: Option<i32>,
    pub hidden: bool,
    pub sort: i32,
    pub welcome_email: Option<String>,
    #[validate(required, min_items(1), max_items(8))]
    pub prices: Vec<PriceInput>,
    #[validate(max_items(20))]
    pub options: Vec<OptionInput>,
    #[serde(default = "manual")]
    pub delivery: String,
    pub delivery_note: Option<String>,
    #[validate(max_length(500))]
    pub download_url: Option<String>,
    pub download_media_id: Option<i64>,
    #[serde(default)]
    pub allow_quantity: bool,
    #[validate(min_value(1), max_value(1000))]
    pub max_quantity: Option<i32>,
    #[validate(max_items(20))]
    #[serde(default)]
    pub custom_fields: Vec<FieldInput>,
    /// New keys for the licence pool, one per line.
    #[validate(max_length(200000))]
    pub new_license_keys: Option<String>,
    /// Other languages' text: name, tagline, description, features, badge, notes and question labels.
    #[serde(default)]
    pub translations: serde_json::Value,
}

fn manual() -> String {
    "manual".into()
}

#[laravel::input]
pub struct FieldInput {
    #[validate(required, max_length(255))]
    pub label: String,
    #[validate(required, one_of("text", "textarea", "url", "email", "select", "checkbox"))]
    pub kind: String,
    #[serde(default)]
    pub required: bool,
    #[validate(max_length(255))]
    pub hint: Option<String>,
    #[validate(max_items(50))]
    #[serde(default)]
    pub choices: Vec<String>,
}

impl ProductForm {
    async fn check_download(&self) -> laravel::Result<()> {
        if let Some(id) = self.download_media_id
            && crate::actions::media::find(id).await?.is_none()
        {
            invalid!(download_media_id => i18n::t("That file is no longer in the media library."));
        }

        Ok(())
    }

    fn check(&self) -> laravel::Result<()> {
        let mut seen = Vec::new();
        for price in &self.prices {
            if !cycle::is_valid(&price.cycle) || seen.contains(&price.cycle) {
                invalid!(prices => i18n::t("Each billing cycle may appear once."));
            }
            seen.push(price.cycle.clone());
        }
        if !catalog::KINDS.iter().any(|(kind, _, _)| *kind == self.kind) {
            invalid!(kind => i18n::t("Choose a product type."));
        }
        if !catalog::DELIVERIES.contains(&self.delivery.as_str()) {
            invalid!(delivery => i18n::t("Choose how this product is delivered."));
        }
        if let Some(url) = self.download_url.as_deref().filter(|url| !url.trim().is_empty())
            && self.download_media_id.is_none()
            && crate::support::blocks::safe_url(url).is_none()
        {
            invalid!(download_url => i18n::t("Enter a full https:// address or a /storage/ path."));
        }
        for field in &self.custom_fields {
            if field.kind == "select" && field.choices.iter().all(|choice| choice.trim().is_empty()) {
                invalid!(custom_fields => i18n::t_with("Add choices for \":label\".", &[("label", &field.label)]));
            }
        }

        Ok(())
    }

    /// Questions with stable keys, so answers in open carts survive label edits.
    fn custom_fields(&self) -> Vec<catalog::CustomField> {
        let mut used: Vec<String> = Vec::new();

        self.custom_fields
            .iter()
            .map(|field| {
                let base = slugify(&field.label).chars().take(40).collect::<String>();
                let base = if base.is_empty() { "field".to_owned() } else { base };
                let mut key = base.clone();
                let mut n = 2;
                while used.contains(&key) {
                    key = format!("{base}-{n}");
                    n += 1;
                }
                used.push(key.clone());

                catalog::CustomField {
                    key,
                    label: field.label.trim().to_owned(),
                    kind: field.kind.clone(),
                    required: field.required,
                    hint: field.hint.clone().filter(|hint| !hint.trim().is_empty()),
                    choices: field
                        .choices
                        .iter()
                        .map(|choice| choice.trim().to_owned())
                        .filter(|choice| !choice.is_empty())
                        .collect(),
                }
            })
            .collect()
    }
}

pub async fn store_product(Valid(form): Valid<ProductForm>) -> laravel::Result<Redirect> {
    form.check()?;
    form.check_download().await?;
    let fields = serde_json::to_value(form.custom_fields())?;
    let download_url = form
        .download_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty() && form.download_media_id.is_none());
    let slug = slugify(&form.slug);
    let features = serde_json::to_value(clean_features(&form.features))?;
    let config = serde_json::json!({ "package": form.module_package });
    let translations = content::clean(&form.translations, &serde_json::Value::Null, content::PRODUCT)?;

    let id = db::transaction(async |_| {
        let id = db::query!(
            "INSERT INTO products (group_id, kind, name, slug, tagline, description, features, badge, module, module_config,
                server_id, auto_setup, requires_domain, free_domain, stock, hidden, sort, welcome_email, delivery,
                delivery_note, download_url, allow_quantity, max_quantity, custom_fields, download_media_id, translations)
             VALUES ({form.group_id}, {form.kind}, {form.name}, {slug}, {form.tagline}, {form.description}, {features},
                {form.badge}, {form.module}, {config}, {form.server_id}, {form.auto_setup}, {form.requires_domain},
                {form.free_domain}, {form.stock}, {form.hidden}, {form.sort}, {form.welcome_email}, {form.delivery},
                {form.delivery_note}, {download_url}, {form.allow_quantity}, {form.max_quantity}, {fields},
                {form.download_media_id}, {translations}) RETURNING id"
        )
        .insert_returning_id()
        .await
        .map_err(unique_slug)?
        .expect("product id");

        save_prices_and_options(id, &form).await?;

        Ok(id)
    })
    .await?;

    add_license_keys(id, &form).await?;
    inertia::flash("success", i18n::t("Product created."))?;
    let key = keys::product_key(id).await?;

    Ok(Redirect::to(format!("/admin/products/{key}/edit")))
}

pub async fn update_product(Params(key): Params<Uuid>, Valid(form): Valid<ProductForm>) -> laravel::Result<Redirect> {
    let id = keys::product(key).await?;
    form.check()?;
    form.check_download().await?;
    let fields = serde_json::to_value(form.custom_fields())?;
    let download_url = form
        .download_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty() && form.download_media_id.is_none());
    let slug = slugify(&form.slug);
    let features = serde_json::to_value(clean_features(&form.features))?;
    let config = serde_json::json!({ "package": form.module_package });
    let saved = content::saved("products", id).await?;
    let translations = content::clean(&form.translations, &saved, content::PRODUCT)?;

    db::transaction(async |_| {
        db::query!(
            "UPDATE products SET group_id = {form.group_id}, kind = {form.kind}, name = {form.name}, slug = {slug},
                tagline = {form.tagline}, description = {form.description}, features = {features}, badge = {form.badge},
                module = {form.module}, module_config = {config}, server_id = {form.server_id}, auto_setup = {form.auto_setup},
                requires_domain = {form.requires_domain}, free_domain = {form.free_domain}, stock = {form.stock},
                hidden = {form.hidden}, sort = {form.sort}, welcome_email = {form.welcome_email},
                delivery = {form.delivery}, delivery_note = {form.delivery_note}, download_url = {download_url},
                allow_quantity = {form.allow_quantity}, max_quantity = {form.max_quantity}, custom_fields = {fields},
                download_media_id = {form.download_media_id}, translations = {translations},
                updated_at = now()
             WHERE id = {id}"
        )
        .update()
        .await
        .map_err(unique_slug)?;

        save_prices_and_options(id, &form).await
    })
    .await?;

    add_license_keys(id, &form).await?;
    inertia::flash("success", i18n::t("Product saved."))?;

    Ok(Redirect::to(format!("/admin/products/{key}/edit")))
}

pub async fn destroy_product(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::product(key).await?;
    let in_use: i64 = db::query!("SELECT COUNT(*) FROM services WHERE product_id = {id}")
        .scalar()
        .await?
        .unwrap_or(0);

    if in_use > 0 {
        db::query!("UPDATE products SET hidden = TRUE WHERE id = {id}")
            .update()
            .await?;
        inertia::flash(
            "success",
            i18n::t("This product has services, so it was hidden from the store instead of deleted."),
        )?;
    } else {
        db::query!("DELETE FROM products WHERE id = {id}").delete().await?;
    }

    Ok(Redirect::to("/admin/products"))
}

async fn add_license_keys(id: i64, form: &ProductForm) -> laravel::Result<()> {
    if let Some(keys) = form.new_license_keys.as_deref().filter(|keys| !keys.trim().is_empty()) {
        let added = licenses::add(id, keys).await?;
        activity::log(
            None,
            None,
            "product.license_keys",
            &format!("{added} licence keys added to product #{id}"),
        )
        .await?;
    }

    Ok(())
}

async fn save_prices_and_options(id: i64, form: &ProductForm) -> laravel::Result<()> {
    db::query!("DELETE FROM product_prices WHERE product_id = {id}")
        .delete()
        .await?;

    for price in &form.prices {
        db::query!(
            "INSERT INTO product_prices (product_id, cycle, price, renew_price, setup_fee, list_price)
             VALUES ({id}, {price.cycle}, {price.price}, {price.renew_price}, {price.setup_fee}, {price.list_price})"
        )
        .insert()
        .await?;
    }

    db::query!("DELETE FROM product_options WHERE product_id = {id}")
        .delete()
        .await?;

    for (sort, option) in form.options.iter().enumerate() {
        let sort = sort as i32;
        let choices: Vec<Choice> = option
            .choices
            .iter()
            .map(|choice| Choice {
                label: choice.label.clone(),
                value: choice.value.clone(),
                monthly: choice.monthly,
            })
            .collect();
        let choices = serde_json::to_value(choices)?;

        db::query!(
            "INSERT INTO product_options (product_id, name, kind, choices, required, sort)
             VALUES ({id}, {option.name}, {option.kind}, {choices}, {option.required}, {sort})"
        )
        .insert()
        .await?;
    }

    Ok(())
}

fn clean_features(features: &[String]) -> Vec<String> {
    features
        .iter()
        .map(|feature| feature.trim().to_owned())
        .filter(|feature| !feature.is_empty())
        .collect()
}

pub fn slugify(value: &str) -> String {
    let mut slug = String::new();

    for c in value.trim().to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }

    slug.trim_end_matches('-').to_owned()
}

fn unique_slug(error: laravel::Error) -> laravel::Error {
    if db::is_unique_violation(&error) {
        let taken: laravel::Result<()> = (|| {
            invalid!(slug => i18n::t("This slug is already used."));
        })();
        taken.unwrap_err()
    } else {
        error
    }
}

pub async fn tlds() -> laravel::Result<Page> {
    let tlds = db::query!("SELECT * FROM tlds ORDER BY sort, tld")
        .select_as::<catalog::Tld>()
        .await?;

    Ok(inertia::render("Admin/Catalog/Tlds", props! { tlds }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct TldForm {
    #[transform(lowercase)]
    #[validate(required, max_length(63))]
    pub tld: String,
    #[validate(min_value(0))]
    pub register_price: i64,
    #[validate(min_value(0))]
    pub transfer_price: i64,
    #[validate(min_value(0))]
    pub renew_price: i64,
    #[validate(required, max_length(40))]
    pub registrar: String,
    pub epp_required: bool,
    pub featured: bool,
    pub enabled: bool,
    pub sort: i32,
}

pub async fn store_tld(Valid(form): Valid<TldForm>) -> laravel::Result<Redirect> {
    let tld = format!(".{}", form.tld.trim().trim_start_matches('.'));

    db::query!(
        "INSERT INTO tlds (tld, register_price, transfer_price, renew_price, registrar, epp_required, featured, enabled, sort)
         VALUES ({tld}, {form.register_price}, {form.transfer_price}, {form.renew_price}, {form.registrar},
            {form.epp_required}, {form.featured}, {form.enabled}, {form.sort})
         ON CONFLICT (tld) DO UPDATE SET register_price = EXCLUDED.register_price, transfer_price = EXCLUDED.transfer_price,
            renew_price = EXCLUDED.renew_price, registrar = EXCLUDED.registrar, epp_required = EXCLUDED.epp_required,
            featured = EXCLUDED.featured, enabled = EXCLUDED.enabled, sort = EXCLUDED.sort"
    )
    .insert()
    .await?;

    Ok(Redirect::to("/admin/tlds"))
}

pub async fn destroy_tld(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::tld(key).await?;
    db::query!("DELETE FROM tlds WHERE id = {id}").delete().await?;

    Ok(Redirect::to("/admin/tlds"))
}

pub async fn coupons() -> laravel::Result<Page> {
    let coupons = db::query!("SELECT * FROM coupons ORDER BY id DESC")
        .select_as::<Coupon>()
        .await?;
    let products = db::query!("SELECT id, uuid, name FROM products ORDER BY name")
        .select()
        .await?
        .into_iter()
        .map(|row| Ok(serde_json::json!({ "id": row.try_get::<i64>("id")?, "name": row.try_get::<String>("name")? })))
        .collect::<laravel::Result<Vec<_>>>()?;
    let cycles = cycle::all();

    Ok(inertia::render(
        "Admin/Catalog/Coupons",
        props! { coupons, products, cycles },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CouponForm {
    pub id: Option<i64>,
    #[transform(uppercase)]
    #[validate(required, max_length(60))]
    pub code: String,
    #[validate(required, one_of("percent", "fixed"))]
    pub kind: String,
    #[validate(min_value(0))]
    pub value: i64,
    pub product_ids: Vec<i64>,
    pub cycles: Vec<String>,
    pub recurring: bool,
    pub new_clients_only: bool,
    pub max_uses: Option<i32>,
    pub starts_at: Option<Date>,
    pub expires_at: Option<Date>,
    pub active: bool,
}

pub async fn save_coupon(Valid(form): Valid<CouponForm>) -> laravel::Result<Redirect> {
    if form.kind == "percent" && form.value > 10_000 {
        invalid!(value => i18n::t("A percentage can't be more than 100%."));
    }

    let product_ids = serde_json::to_value(&form.product_ids)?;
    let cycles = serde_json::to_value(&form.cycles)?;
    let code = form.code.trim().to_owned();

    let result = match form.id {
        Some(id) => db::query!(
            "UPDATE coupons SET code = {code}, kind = {form.kind}, value = {form.value}, product_ids = {product_ids},
                cycles = {cycles}, recurring = {form.recurring}, new_clients_only = {form.new_clients_only},
                max_uses = {form.max_uses}, starts_at = {form.starts_at}, expires_at = {form.expires_at}, active = {form.active}
             WHERE id = {id}"
        )
        .update()
        .await
        .map(drop),
        None => db::query!(
            "INSERT INTO coupons (code, kind, value, product_ids, cycles, recurring, new_clients_only, max_uses, starts_at, expires_at, active)
             VALUES ({code}, {form.kind}, {form.value}, {product_ids}, {cycles}, {form.recurring}, {form.new_clients_only},
                {form.max_uses}, {form.starts_at}, {form.expires_at}, {form.active})"
        )
        .insert()
        .await
        .map(drop),
    };

    if let Err(error) = result {
        if db::is_unique_violation(&error) {
            invalid!(code => i18n::t("That code is already in use."));
        }
        return Err(error);
    }

    Ok(Redirect::to("/admin/coupons"))
}

pub async fn destroy_coupon(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::coupon(key).await?;
    db::query!("DELETE FROM coupons WHERE id = {id}").delete().await?;

    Ok(Redirect::to("/admin/coupons"))
}
