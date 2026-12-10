use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use super::Filters;
use crate::actions::activity;
use crate::http::handlers::cart_items::is_hostname;
use crate::models::Domain;
use crate::support::i18n;
use crate::support::{catalog, cycle, keys};

#[derive(Serialize, db::FromRow)]
struct DomainRow {
    id: i64,
    uuid: Uuid,
    user_uuid: Uuid,
    name: String,
    client: String,
    user_id: i64,
    kind: String,
    registrar: String,
    status: String,
    expiry_date: Option<Date>,
    next_due_date: Option<Date>,
    billing_cycle: String,
    recurring_amount: i64,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let search = filters.search();
    let status = filters.status.clone();
    let (limit, offset) = (Filters::PER_PAGE, filters.offset());

    let domains = db::query!(
        "SELECT d.id, d.uuid, d.name, u.name AS client, d.user_id, u.uuid AS user_uuid, d.kind, d.registrar, d.status, d.expiry_date, d.next_due_date,
            d.billing_cycle, d.recurring_amount
         FROM domains d JOIN users u ON u.id = d.user_id
         WHERE ({search}::text IS NULL OR d.name ILIKE {search} OR u.name ILIKE {search})
           AND ({status}::text IS NULL OR d.status = {status})
         ORDER BY d.expiry_date NULLS FIRST, d.id DESC LIMIT {limit} OFFSET {offset}"
    )
    .select_as::<DomainRow>()
    .await?;
    let total: i64 = db::query!(
        "SELECT COUNT(*) FROM domains d JOIN users u ON u.id = d.user_id
         WHERE ({search}::text IS NULL OR d.name ILIKE {search} OR u.name ILIKE {search})
           AND ({status}::text IS NULL OR d.status = {status})"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    let meta = filters.meta(total);

    Ok(inertia::render("Admin/Domains/Index", props! { domains, meta }))
}

#[laravel::query]
pub struct NewDomainQuery {
    pub client: Option<Uuid>,
}

pub async fn create(Query(query): Query<NewDomainQuery>) -> laravel::Result<Page> {
    let clients = super::clients_options().await?;
    let client_id = match query.client {
        Some(key) => Some(keys::client(key).await?),
        None => None,
    };

    Ok(inertia::render(
        "Admin/Domains/Form",
        props! { domain => serde_json::Value::Null, clients, client_id, cycles => cycles() },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DomainForm {
    #[validate(required)]
    pub user_id: i64,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, one_of("register", "transfer", "existing"))]
    pub kind: String,
    #[validate(required, max_length(40))]
    pub registrar: String,
    #[validate(required, one_of("pending", "active", "expired", "cancelled", "transferred_away"))]
    pub status: String,
    #[validate(required)]
    pub billing_cycle: String,
    #[validate(min_value(0))]
    pub recurring_amount: i64,
    pub registration_date: Option<Date>,
    pub expiry_date: Option<Date>,
    pub next_due_date: Option<Date>,
    pub auto_renew: bool,
    pub nameservers: Vec<String>,
    pub admin_notes: Option<String>,
}

pub async fn store(Valid(form): Valid<DomainForm>) -> laravel::Result<Redirect> {
    let (name, tld, nameservers) = validated(&form)?;

    let id = db::query!(
        "INSERT INTO domains (user_id, name, tld, kind, registrar, status, billing_cycle, recurring_amount,
            registration_date, expiry_date, next_due_date, auto_renew, nameservers, admin_notes)
         VALUES ({form.user_id}, {name}, {tld}, {form.kind}, {form.registrar}, {form.status}, {form.billing_cycle},
            {form.recurring_amount}, {form.registration_date}, {form.expiry_date}, {form.next_due_date}, {form.auto_renew},
            {nameservers}, {form.admin_notes}) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("domain id");

    activity::log(
        Some(form.user_id),
        None,
        "domain.added",
        &format!("Domain {name} added by staff"),
    )
    .await?;

    let key = keys::domain_key(id).await?;

    Ok(Redirect::to(format!("/admin/domains/{key}")))
}

pub async fn show(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::domain(key).await?;
    let domain = Domain::find(id).await?.or_abort(404)?;
    let clients = super::clients_options().await?;
    let client_id = Some(domain.user_id);
    let epp_code = domain
        .epp_code
        .as_deref()
        .and_then(|code| laravel::crypt::decrypt_string(code).ok());

    Ok(inertia::render(
        "Admin/Domains/Form",
        props! { domain, clients, client_id, epp_code, cycles => cycles() },
    ))
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<DomainForm>) -> laravel::Result<Redirect> {
    let id = keys::domain(key).await?;
    Domain::find(id).await?.or_abort(404)?;
    let (name, tld, nameservers) = validated(&form)?;

    db::query!(
        "UPDATE domains SET user_id = {form.user_id}, name = {name}, tld = {tld}, kind = {form.kind},
            registrar = {form.registrar}, status = {form.status}, billing_cycle = {form.billing_cycle},
            recurring_amount = {form.recurring_amount}, registration_date = {form.registration_date},
            expiry_date = {form.expiry_date}, next_due_date = {form.next_due_date}, auto_renew = {form.auto_renew},
            nameservers = {nameservers}, admin_notes = {form.admin_notes}, updated_at = now()
         WHERE id = {id}"
    )
    .update()
    .await?;

    inertia::flash("success", i18n::t("Domain saved."))?;

    Ok(Redirect::to(format!("/admin/domains/{key}")))
}

fn validated(form: &DomainForm) -> laravel::Result<(String, String, serde_json::Value)> {
    let name = catalog::normalize_domain(&form.name);

    if !is_hostname(&name) {
        invalid!(name => i18n::t("Enter a valid domain name."));
    }
    if !cycle::is_valid(&form.billing_cycle) {
        invalid!(billing_cycle => i18n::t("Choose a billing cycle."));
    }

    let tld = name
        .split_once('.')
        .map(|(_, rest)| format!(".{rest}"))
        .unwrap_or_default();
    let nameservers: Vec<String> = form
        .nameservers
        .iter()
        .map(|ns| ns.trim().to_lowercase())
        .filter(|ns| !ns.is_empty())
        .collect();

    Ok((name, tld, serde_json::to_value(nameservers)?))
}

fn cycles() -> Vec<&'static str> {
    vec![
        "monthly",
        "quarterly",
        "semiannually",
        "annually",
        "biennially",
        "triennially",
    ]
}
