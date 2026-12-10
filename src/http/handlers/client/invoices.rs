use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use super::dashboard::InvoiceRow;
use crate::actions::invoices;
use crate::models::User;
use crate::support::settings;
use crate::support::{i18n, keys};

#[derive(Serialize, db::FromRow)]
pub struct PaymentRow {
    pub id: i64,
    pub gateway: String,
    pub reference: Option<String>,
    pub amount: i64,
    pub created_at: Timestamp,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let user_id = user.id as i64;
    let invoices = db::query!(
        "SELECT id, uuid, number, status, issue_date, due_date, total, amount_paid FROM invoices
         WHERE user_id = {user_id} ORDER BY issue_date DESC, id DESC"
    )
    .select_as::<InvoiceRow>()
    .await?;

    Ok(inertia::render("Client/Invoices/Index", props! { invoices }))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::invoice(key).await?;
    let invoice = invoices::find(id)
        .await?
        .filter(|invoice| invoice.user_id == user.id as i64)
        .or_abort(404)?;

    Ok(inertia::render(
        "Client/Invoices/Show",
        invoice_props(invoice, &user).await?,
    ))
}

pub async fn invoice_props(invoice: invoices::Invoice, user: &User) -> laravel::Result<laravel::inertia::Props> {
    let settings = settings::get().await?;
    let items = invoices::items(invoice.id).await?;
    let payments = db::query!(
        "SELECT id, gateway, reference, amount, created_at FROM payments WHERE invoice_id = {invoice.id} ORDER BY id"
    )
    .select_as::<PaymentRow>()
    .await?;
    let balance = invoice.balance();
    let company = json!({
        "name": settings.company_name,
        "email": settings.company_email,
        "address": settings.company_address,
        "tax_name": settings.tax_name,
    });
    let client = json!({
        "uuid": user.uuid, "name": user.name, "email": user.email, "company": user.company, "address1": user.address1,
        "address2": user.address2, "city": user.city, "state": user.state, "postcode": user.postcode,
        "country": user.country, "credit": user.credit,
    });
    let gateways = json!({
        "stripe": settings.stripe_enabled,
        "paypal": settings.paypal_enabled,
        "manual": settings.manual_enabled.then(|| json!({
            "title": settings.manual_title,
            "instructions": crate::support::markdown::to_html(&settings.manual_instructions),
        })),
    });

    let notes = crate::support::markdown::to_html_option(invoice.notes.as_deref());

    Ok(props! { invoice, items, payments, balance, company, client, gateways, notes })
}

pub async fn apply_credit(
    Authenticated(user): Authenticated<User>,
    Params(key): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let id = keys::invoice(key).await?;
    let invoice = invoices::find(id)
        .await?
        .filter(|invoice| invoice.user_id == user.id as i64)
        .or_abort(404)?;

    if invoices::apply_credit(invoice.id).await? {
        inertia::flash("success", i18n::t("Your account credit paid this invoice."))?;
    } else {
        inertia::flash("success", i18n::t("Account credit applied."))?;
    }

    Ok(Redirect::to(format!("/client/invoices/{key}")))
}
