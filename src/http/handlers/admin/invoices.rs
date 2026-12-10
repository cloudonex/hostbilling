use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use super::Filters;
use crate::actions::invoices::{self, NewItem};
use crate::models::User;
use crate::support::{i18n, keys};

#[derive(Serialize, db::FromRow)]
struct InvoiceRow {
    id: i64,
    uuid: Uuid,
    user_uuid: Uuid,
    number: String,
    client: String,
    user_id: i64,
    status: String,
    issue_date: Date,
    due_date: Date,
    total: i64,
    amount_paid: i64,
}

#[derive(Serialize, db::FromRow)]
struct PaymentRow {
    id: i64,
    invoice_uuid: Option<Uuid>,
    invoice_id: Option<i64>,
    invoice_number: Option<String>,
    client: String,
    gateway: String,
    reference: Option<String>,
    amount: i64,
    fee: i64,
    created_at: Timestamp,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let search = filters.search();
    let status = filters.status.clone();
    let (limit, offset) = (Filters::PER_PAGE, filters.offset());

    let invoices = db::query!(
        "SELECT i.id, i.uuid, i.number, u.name AS client, i.user_id, u.uuid AS user_uuid, CASE WHEN i.status = 'unpaid' AND i.due_date < CURRENT_DATE
                THEN 'overdue' ELSE i.status END AS status, i.issue_date, i.due_date, i.total, i.amount_paid
         FROM invoices i JOIN users u ON u.id = i.user_id
         WHERE ({search}::text IS NULL OR i.number ILIKE {search} OR u.name ILIKE {search})
           AND ({status}::text IS NULL OR i.status = {status} OR ({status} = 'overdue' AND i.status = 'unpaid' AND i.due_date < CURRENT_DATE))
         ORDER BY i.id DESC LIMIT {limit} OFFSET {offset}"
    )
    .select_as::<InvoiceRow>()
    .await?;
    let total: i64 = db::query!(
        "SELECT COUNT(*) FROM invoices i JOIN users u ON u.id = i.user_id
         WHERE ({search}::text IS NULL OR i.number ILIKE {search} OR u.name ILIKE {search})
           AND ({status}::text IS NULL OR i.status = {status} OR ({status} = 'overdue' AND i.status = 'unpaid' AND i.due_date < CURRENT_DATE))"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    let meta = filters.meta(total);

    Ok(inertia::render("Admin/Invoices/Index", props! { invoices, meta }))
}

#[laravel::query]
pub struct NewInvoiceQuery {
    pub client: Option<Uuid>,
}

pub async fn create(Query(query): Query<NewInvoiceQuery>) -> laravel::Result<Page> {
    let clients = super::clients_options().await?;
    let client_id = match query.client {
        Some(key) => Some(keys::client(key).await?),
        None => None,
    };

    Ok(inertia::render("Admin/Invoices/Create", props! { clients, client_id }))
}

#[laravel::input]
pub struct LineInput {
    #[validate(required, max_length(1000))]
    pub description: String,
    #[validate(min_value(1))]
    pub quantity: i32,
    pub unit_amount: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewInvoice {
    #[validate(required)]
    pub user_id: i64,
    #[validate(required)]
    pub due_date: Date,
    #[validate(required, min_items(1), max_items(100))]
    pub items: Vec<LineInput>,
    pub notes: Option<String>,
    #[serde(default)]
    pub send_email: bool,
}

pub async fn store(Valid(form): Valid<NewInvoice>) -> laravel::Result<Redirect> {
    User::find(form.user_id as u64).await?.or_abort(404)?;

    let items = form
        .items
        .iter()
        .map(|line| {
            let mut item = NewItem::manual(&line.description, line.unit_amount);
            item.quantity = line.quantity;
            item
        })
        .collect();
    let invoice = invoices::create(form.user_id, items, Some(form.due_date), form.notes.clone()).await?;

    if form.send_email {
        invoices::notify_created(&invoice).await?;
    }

    let key = keys::invoice_key(invoice.id).await?;

    Ok(Redirect::to(format!("/admin/invoices/{key}")))
}

pub async fn show(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::invoice(key).await?;
    let invoice = invoices::find(id).await?.or_abort(404)?;
    let user = User::find(invoice.user_id as u64).await?.or_abort(404)?;
    let props = crate::http::handlers::client::invoices::invoice_props(invoice, &user).await?;

    Ok(inertia::render("Admin/Invoices/Show", props))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateInvoice {
    #[validate(required, one_of("unpaid", "paid", "cancelled", "refunded"))]
    pub status: String,
    #[validate(required)]
    pub due_date: Date,
    pub notes: Option<String>,
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<UpdateInvoice>) -> laravel::Result<Redirect> {
    let id = keys::invoice(key).await?;
    let invoice = invoices::find(id).await?.or_abort(404)?;

    if form.status == "paid" && invoice.status != "paid" {
        invalid!(status => i18n::t("Record a payment to mark an invoice paid."));
    }

    db::query!(
        "UPDATE invoices SET status = {form.status}, due_date = {form.due_date}, notes = {form.notes}, updated_at = now()
         WHERE id = {id}"
    )
    .update()
    .await?;

    inertia::flash("success", i18n::t("Invoice saved."))?;

    Ok(Redirect::to(format!("/admin/invoices/{key}")))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ManualPayment {
    #[validate(required, min_value(1))]
    pub amount: i64,
    #[validate(required, max_length(30))]
    pub gateway: String,
    #[validate(max_length(255))]
    pub reference: Option<String>,
    #[validate(min_value(0))]
    #[serde(default)]
    pub fee: i64,
    pub notes: Option<String>,
}

pub async fn add_payment(Params(key): Params<Uuid>, Valid(form): Valid<ManualPayment>) -> laravel::Result<Redirect> {
    let id = keys::invoice(key).await?;
    let invoice = invoices::find(id).await?.or_abort(404)?;

    if invoice.status == "cancelled" {
        invalid!(amount => i18n::t("This invoice is cancelled."));
    }

    let reference = form
        .reference
        .clone()
        .unwrap_or_else(|| format!("manual-{}", laravel::str::ulid()));
    let settled = invoices::apply_payment(
        id,
        &form.gateway,
        Some(&reference),
        form.amount,
        form.fee,
        form.notes.as_deref(),
    )
    .await?;

    inertia::flash(
        "success",
        if settled {
            i18n::t("Payment recorded. The invoice is paid.")
        } else {
            i18n::t("Payment recorded.")
        },
    )?;

    Ok(Redirect::to(format!("/admin/invoices/{key}")))
}

pub async fn remind(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::invoice(key).await?;
    let invoice = invoices::find(id).await?.or_abort(404)?;

    invoices::notify_created(&invoice).await?;
    db::query!("UPDATE invoices SET reminded_at = now() WHERE id = {id}")
        .update()
        .await?;
    inertia::flash("success", i18n::t("Invoice emailed to the client."))?;

    Ok(Redirect::to(format!("/admin/invoices/{key}")))
}

pub async fn payments(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let search = filters.search();
    let (limit, offset) = (Filters::PER_PAGE, filters.offset());

    let payments = db::query!(
        "SELECT p.id, p.invoice_id, i.uuid AS invoice_uuid, i.number AS invoice_number, u.name AS client, p.gateway, p.reference, p.amount, p.fee, p.created_at
         FROM payments p JOIN users u ON u.id = p.user_id LEFT JOIN invoices i ON i.id = p.invoice_id
         WHERE ({search}::text IS NULL OR p.reference ILIKE {search} OR u.name ILIKE {search} OR i.number ILIKE {search})
         ORDER BY p.id DESC LIMIT {limit} OFFSET {offset}"
    )
    .select_as::<PaymentRow>()
    .await?;
    let total: i64 = db::query!(
        "SELECT COUNT(*) FROM payments p JOIN users u ON u.id = p.user_id LEFT JOIN invoices i ON i.id = p.invoice_id
         WHERE ({search}::text IS NULL OR p.reference ILIKE {search} OR u.name ILIKE {search} OR i.number ILIKE {search})"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    let meta = filters.meta(total);

    Ok(inertia::render("Admin/Payments/Index", props! { payments, meta }))
}
