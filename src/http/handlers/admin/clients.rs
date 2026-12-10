use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use super::Filters;
use crate::actions::{activity, tax_ids};
use crate::http::handlers::client::dashboard::{DomainRow, InvoiceRow, ServiceRow};
use crate::models::User;
use crate::support::{i18n, keys};

#[derive(Serialize, db::FromRow)]
struct ClientRow {
    id: i64,
    uuid: Uuid,
    name: String,
    email: String,
    company: Option<String>,
    status: String,
    role: String,
    credit: i64,
    services: i64,
    unpaid: i64,
    created_at: Timestamp,
}

#[derive(Serialize, db::FromRow)]
struct ActivityRow {
    id: i64,
    action: String,
    description: String,
    created_at: Timestamp,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let search = filters.search();
    let status = filters.status.clone();
    let (limit, offset) = (Filters::PER_PAGE, filters.offset());

    let clients = db::query!(
        "SELECT u.id, u.uuid, u.name, u.email, u.company, u.status, u.role, u.credit, u.created_at,
            (SELECT COUNT(*) FROM services s WHERE s.user_id = u.id AND s.status = 'active') AS services,
            (SELECT COALESCE(SUM(total - amount_paid), 0) FROM invoices i WHERE i.user_id = u.id AND i.status = 'unpaid')::bigint AS unpaid
         FROM users u
         WHERE ({search}::text IS NULL OR u.name ILIKE {search} OR u.email ILIKE {search} OR u.company ILIKE {search})
           AND ({status}::text IS NULL OR u.status = {status} OR u.role = {status})
         ORDER BY u.id DESC LIMIT {limit} OFFSET {offset}"
    )
    .select_as::<ClientRow>()
    .await?;
    let total: i64 = db::query!(
        "SELECT COUNT(*) FROM users u
         WHERE ({search}::text IS NULL OR u.name ILIKE {search} OR u.email ILIKE {search} OR u.company ILIKE {search})
           AND ({status}::text IS NULL OR u.status = {status} OR u.role = {status})"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    let meta = filters.meta(total);

    Ok(inertia::render("Admin/Clients/Index", props! { clients, meta }))
}

pub async fn create() -> Page {
    inertia::render("Admin/Clients/Form", props! { client => serde_json::Value::Null })
}

#[laravel::input]
#[validate(authenticated)]
pub struct ClientForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub email: String,
    pub password: Option<Password>,
    #[validate(required, one_of("client", "admin"))]
    pub role: String,
    #[validate(required, one_of("active", "inactive", "closed"))]
    pub status: String,
    #[validate(max_length(255))]
    pub company: Option<String>,
    #[validate(max_length(50))]
    pub phone: Option<String>,
    #[validate(max_length(255))]
    pub address1: Option<String>,
    #[validate(max_length(255))]
    pub address2: Option<String>,
    #[validate(max_length(120))]
    pub city: Option<String>,
    #[validate(max_length(120))]
    pub state: Option<String>,
    #[validate(max_length(30))]
    pub postcode: Option<String>,
    #[transform(uppercase)]
    #[validate(max_length(2))]
    pub country: Option<String>,
    #[validate(max_length(50))]
    pub tax_id: Option<String>,
    /// Never charged tax, such as a charity or a government body with an exemption.
    #[serde(default)]
    pub tax_exempt: bool,
    pub admin_notes: Option<String>,
}

pub async fn store(Valid(form): Valid<ClientForm>) -> laravel::Result<Redirect> {
    if User::query()
        .filter(User::email.eq(form.email.as_str()))
        .exists()
        .await?
    {
        invalid!(email => i18n::t("A client with this email already exists."));
    }

    let password = form
        .password
        .clone()
        .unwrap_or_else(|| Password::from(laravel::str::random(24)));
    let checked = tax_ids::check(form.tax_id.as_deref(), form.country.as_deref()).await?;
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &password,
        role: form.role.clone(),
        status: form.status.clone(),
        company: form.company.clone(),
        phone: form.phone.clone(),
        address1: form.address1.clone(),
        address2: form.address2.clone(),
        city: form.city.clone(),
        state: form.state.clone(),
        postcode: form.postcode.clone(),
        country: form.country.clone(),
        tax_id: checked.tax_id,
        tax_id_status: checked.status,
        tax_exempt: form.tax_exempt,
        admin_notes: form.admin_notes.clone(),
    })
    .await?;

    Ok(Redirect::to(format!("/admin/clients/{}", user.uuid)))
}

pub async fn show(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::client(key).await?;
    let user = User::find(id as u64).await?.or_abort(404)?;
    let services: Vec<ServiceRow> = crate::http::handlers::client::dashboard::services(id, None).await?;
    let domains = db::query!(
        "SELECT id, uuid, name, status, kind, expiry_date, next_due_date, auto_renew, recurring_amount, billing_cycle
         FROM domains WHERE user_id = {id} ORDER BY name"
    )
    .select_as::<DomainRow>()
    .await?;
    let invoices = db::query!(
        "SELECT id, uuid, number, status, issue_date, due_date, total, amount_paid FROM invoices WHERE user_id = {id} ORDER BY id DESC LIMIT 50"
    )
    .select_as::<InvoiceRow>()
    .await?;
    let activity = db::query!(
        "SELECT id, action, description, created_at FROM activity_log WHERE user_id = {id} ORDER BY id DESC LIMIT 30"
    )
    .select_as::<ActivityRow>()
    .await?;

    Ok(inertia::render(
        "Admin/Clients/Show",
        props! { client => profile(&user), services, domains, invoices, activity },
    ))
}

pub async fn edit(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::client(key).await?;
    let user = User::find(id as u64).await?.or_abort(404)?;

    Ok(inertia::render(
        "Admin/Clients/Form",
        props! { client => profile(&user) },
    ))
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<ClientForm>) -> laravel::Result<Redirect> {
    let id = keys::client(key).await?;
    let mut user = User::find(id as u64).await?.or_abort(404)?;
    let email = form.email.clone();

    if db::query!("SELECT 1 FROM users WHERE email = {email} AND id <> {id}")
        .select_one()
        .await?
        .is_some()
    {
        invalid!(email => i18n::t("Another client already uses this email."));
    }
    let checked = tax_ids::for_client(Some(&user), form.tax_id.as_deref(), form.country.as_deref()).await?;

    update!(user {
        name: form.name,
        email: form.email,
        role: form.role,
        status: form.status,
        company: form.company,
        phone: form.phone,
        address1: form.address1,
        address2: form.address2,
        city: form.city,
        state: form.state,
        postcode: form.postcode,
        country: form.country,
        tax_id: checked.tax_id,
        tax_id_status: checked.status,
        tax_exempt: form.tax_exempt,
        admin_notes: form.admin_notes,
    })
    .await?;

    if let Some(password) = &form.password {
        update!(user { password: password }).await?;
    }

    inertia::flash("success", i18n::t("Client saved."))?;

    Ok(Redirect::to(format!("/admin/clients/{key}")))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreditAdjustment {
    /// Cents; negative removes credit.
    #[validate(required)]
    pub amount: i64,
    #[validate(required, max_length(255))]
    pub description: String,
}

pub async fn adjust_credit(
    Params(key): Params<Uuid>,
    Valid(form): Valid<CreditAdjustment>,
) -> laravel::Result<Redirect> {
    let id = keys::client(key).await?;
    db::query!("UPDATE users SET credit = GREATEST(credit + {form.amount}, 0) WHERE id = {id}")
        .update()
        .await?;
    activity::log(
        Some(id),
        None,
        "credit.adjusted",
        &format!("Credit adjusted by {} cents: {}", form.amount, form.description),
    )
    .await?;
    inertia::flash("success", i18n::t("Credit balance updated."))?;

    Ok(Redirect::to(format!("/admin/clients/{key}")))
}

fn profile(user: &User) -> serde_json::Value {
    json!({
        "id": user.id, "uuid": user.uuid, "name": user.name, "email": user.email, "role": user.role, "status": user.status,
        "company": user.company, "phone": user.phone, "address1": user.address1, "address2": user.address2,
        "city": user.city, "state": user.state, "postcode": user.postcode, "country": user.country,
        "tax_id": user.tax_id, "tax_id_status": user.tax_id_status, "tax_exempt": user.tax_exempt,
        "credit": user.credit, "admin_notes": user.admin_notes, "created_at": user.created_at,
    })
}
