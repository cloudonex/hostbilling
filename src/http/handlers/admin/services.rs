use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::session::Session;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use serde::Serialize;

use super::Filters;
use crate::actions::{licenses, provisioning};
use crate::http::handlers::client::dashboard::InvoiceRow;
use crate::models::Service;
use crate::support::{audit, i18n, keys};
use crate::support::{catalog, cycle};

#[derive(Serialize, db::FromRow)]
struct ServiceRow {
    id: i64,
    uuid: Uuid,
    user_uuid: Uuid,
    product: String,
    kind: String,
    client: String,
    user_id: i64,
    domain: Option<String>,
    status: String,
    billing_cycle: String,
    recurring_amount: i64,
    next_due_date: Option<Date>,
    cancel_requested: bool,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let search = filters.search();
    let status = filters.status.clone();
    let (limit, offset) = (Filters::PER_PAGE, filters.offset());

    let services = db::query!(
        "SELECT s.id, s.uuid, p.name AS product, p.kind, u.name AS client, s.user_id, u.uuid AS user_uuid, s.domain, s.status, s.billing_cycle,
            s.recurring_amount, s.next_due_date, s.cancel_requested_at IS NOT NULL AS cancel_requested
         FROM services s JOIN products p ON p.id = s.product_id JOIN users u ON u.id = s.user_id
         WHERE ({search}::text IS NULL OR s.domain ILIKE {search} OR u.name ILIKE {search} OR p.name ILIKE {search})
           AND ({status}::text IS NULL OR s.status = {status})
         ORDER BY s.id DESC LIMIT {limit} OFFSET {offset}"
    )
    .select_as::<ServiceRow>()
    .await?;
    let total: i64 = db::query!(
        "SELECT COUNT(*) FROM services s JOIN products p ON p.id = s.product_id JOIN users u ON u.id = s.user_id
         WHERE ({search}::text IS NULL OR s.domain ILIKE {search} OR u.name ILIKE {search} OR p.name ILIKE {search})
           AND ({status}::text IS NULL OR s.status = {status})"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    let meta = filters.meta(total);

    Ok(inertia::render("Admin/Services/Index", props! { services, meta }))
}

pub async fn show(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::service(key).await?;
    let service = Service::find(id).await?.or_abort(404)?;
    let product = catalog::product(service.product_id).await?.or_abort(404)?;
    let client = db::query!("SELECT uuid, name, email FROM users WHERE id = {service.user_id}")
        .select_one()
        .await?
        .or_abort(404)?;
    let client = serde_json::json!({
        "id": service.user_id,
        "uuid": client.try_get::<Uuid>("uuid")?,
        "name": client.try_get::<String>("name")?,
        "email": client.try_get::<String>("email")?,
    });
    let invoices = db::query!(
        "SELECT DISTINCT i.id, i.uuid, i.number, i.status, i.issue_date, i.due_date, i.total, i.amount_paid
         FROM invoices i JOIN invoice_items ii ON ii.invoice_id = i.id
         WHERE ii.related_kind IN ('service', 'setup') AND ii.related_id = {id} ORDER BY i.issue_date DESC"
    )
    .select_as::<InvoiceRow>()
    .await?;
    let password = service.plain_password();
    let license_key = service.plain_license_key();
    let license_stock = licenses::available(product.id).await?;
    let servers = super::servers::options().await?;
    let product = serde_json::json!({
        "id": product.id, "name": product.name, "module": product.module, "kind": product.kind,
        "hosting": product.is_hosting(), "delivery": product.delivery, "download_url": product.download_url,
    });
    let cycles = cycle::all();

    Ok(inertia::render(
        "Admin/Services/Show",
        props! { service, product, client, invoices, password, license_key, license_stock, servers, cycles },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateService {
    #[validate(required, one_of("pending", "active", "suspended", "terminated", "cancelled"))]
    pub status: String,
    #[validate(max_length(255))]
    pub domain: Option<String>,
    #[validate(required)]
    pub billing_cycle: String,
    #[validate(min_value(0))]
    pub recurring_amount: i64,
    pub next_due_date: Option<Date>,
    pub server_id: Option<i64>,
    #[validate(max_length(255))]
    pub username: Option<String>,
    #[validate(max_length(255))]
    pub password: Option<String>,
    #[validate(max_length(64))]
    pub dedicated_ip: Option<String>,
    pub access_details: Option<String>,
    pub admin_notes: Option<String>,
    #[validate(max_length(20000))]
    pub license_key: Option<String>,
    #[validate(min_value(1), max_value(1000))]
    pub quantity: Option<i32>,
    #[serde(default)]
    pub clear_cancellation: bool,
}

/// Stores staff-entered licence keys encrypted; a blank field leaves the current keys alone.
async fn save_license_key(id: i64, keys: Option<&str>) -> laravel::Result<()> {
    let Some(keys) = keys.map(str::trim).filter(|keys| !keys.is_empty()) else {
        return Ok(());
    };
    let encrypted = laravel::crypt::encrypt_string(keys)?;

    db::query!("UPDATE services SET license_key = {encrypted}, updated_at = now() WHERE id = {id}")
        .update()
        .await?;

    Ok(())
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<UpdateService>) -> laravel::Result<Redirect> {
    let id = keys::service(key).await?;
    Service::find(id).await?.or_abort(404)?;

    if !cycle::is_valid(&form.billing_cycle) {
        laravel::validation::invalid!(billing_cycle => i18n::t("Choose a billing cycle."));
    }

    let password = form
        .password
        .as_deref()
        .map(laravel::crypt::encrypt_string)
        .transpose()?;

    db::query!(
        "UPDATE services SET status = {form.status}, domain = {form.domain}, billing_cycle = {form.billing_cycle},
            recurring_amount = {form.recurring_amount}, next_due_date = {form.next_due_date}, server_id = {form.server_id},
            username = {form.username}, password = COALESCE({password}, password), dedicated_ip = {form.dedicated_ip},
            access_details = {form.access_details}, admin_notes = {form.admin_notes},
            quantity = COALESCE({form.quantity}, quantity),
            cancel_requested_at = CASE WHEN {form.clear_cancellation} THEN NULL ELSE cancel_requested_at END,
            updated_at = now()
         WHERE id = {id}"
    )
    .update()
    .await?;
    save_license_key(id, form.license_key.as_deref()).await?;

    inertia::flash("success", i18n::t("Service saved."))?;

    Ok(Redirect::to(format!("/admin/services/{key}")))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Activation {
    pub server_id: Option<i64>,
    #[validate(max_length(255))]
    pub username: Option<String>,
    #[validate(max_length(255))]
    pub password: Option<String>,
    #[validate(max_length(64))]
    pub dedicated_ip: Option<String>,
    pub access_details: Option<String>,
    /// One licence key per line.
    #[validate(max_length(20000))]
    pub license_key: Option<String>,
    #[serde(default)]
    pub send_email: bool,
}

/// Manual provisioning: staff set the account up themselves and record (and email) the access details.
pub async fn activate(Params(key): Params<Uuid>, Valid(form): Valid<Activation>) -> laravel::Result<Redirect> {
    let id = keys::service(key).await?;
    Service::find(id).await?.or_abort(404)?;
    save_license_key(id, form.license_key.as_deref()).await?;

    provisioning::activate(
        id,
        form.server_id,
        form.username,
        form.password,
        form.dedicated_ip,
        form.access_details,
        form.send_email,
    )
    .await?;
    inertia::flash(
        "success",
        if form.send_email {
            i18n::t("Service activated and the welcome email is on its way.")
        } else {
            i18n::t("Service activated.")
        },
    )?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ModuleCommand {
    #[validate(
        required,
        one_of("create", "deliver", "suspend", "unsuspend", "terminate", "cancel", "welcome")
    )]
    pub action: String,
    #[validate(max_length(255))]
    pub reason: Option<String>,
}

pub async fn command(
    Params(key): Params<Uuid>,
    session: Session,
    Valid(form): Valid<ModuleCommand>,
) -> laravel::Result<Redirect> {
    let id = keys::service(key).await?;
    let service = Service::find(id).await?.or_abort(404)?;

    let result = match form.action.as_str() {
        "create" => provisioning::provision(id).await,
        "welcome" => provisioning::send_welcome_email(&service).await,
        "deliver" => provisioning::deliver_now(id).await,
        action => provisioning::run_action(id, action, form.reason.as_deref()).await,
    };

    let reason = form.reason.as_deref().filter(|reason| !reason.trim().is_empty());
    let outcome = match &result {
        Ok(()) => String::new(),
        Err(error) => format!(", failed: {error}"),
    };
    audit::detail(
        &session,
        match reason {
            Some(reason) => format!("{} ({reason}){outcome}", form.action),
            None => format!("{}{outcome}", form.action),
        },
    );

    match result {
        Ok(()) => inertia::flash("success", i18n::t_with("Done: :action.", &[("action", &form.action)]))?,
        Err(error) => inertia::flash(
            "error",
            i18n::t_with(
                "The :action command failed: :error",
                &[("action", &form.action), ("error", &error)],
            ),
        )?,
    }

    Ok(Redirect::to(format!("/admin/services/{key}")))
}
