use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use super::Filters;
use crate::actions::pdfs;
use crate::actions::quotes::{self, QuoteItem};
use crate::mail::{self, Notice};
use crate::support::i18n;
use crate::support::{keys, numbers, settings};

#[derive(Serialize, db::FromRow)]
struct QuoteRow {
    id: i64,
    uuid: Uuid,
    number: String,
    subject: String,
    client: Option<String>,
    status: String,
    valid_until: Date,
    total: i64,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let status = filters.status.clone();
    let (limit, offset) = (Filters::PER_PAGE, filters.offset());

    let quotes = db::query!(
        "SELECT q.id, q.uuid, q.number, q.subject, COALESCE(u.name, q.lead_name) AS client, q.status, q.valid_until, q.total
         FROM quotes q LEFT JOIN users u ON u.id = q.user_id
         WHERE ({status}::text IS NULL OR q.status = {status})
         ORDER BY q.id DESC LIMIT {limit} OFFSET {offset}"
    )
    .select_as::<QuoteRow>()
    .await?;
    let total: i64 = db::query!("SELECT COUNT(*) FROM quotes WHERE ({status}::text IS NULL OR status = {status})")
        .scalar()
        .await?
        .unwrap_or(0);
    let meta = filters.meta(total);

    Ok(inertia::render("Admin/Quotes/Index", props! { quotes, meta }))
}

pub async fn create() -> laravel::Result<Page> {
    let clients = super::clients_options().await?;

    Ok(inertia::render(
        "Admin/Quotes/Form",
        props! { quote => serde_json::Value::Null, items => Vec::<QuoteItem>::new(), clients },
    ))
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
pub struct QuoteForm {
    pub user_id: Option<i64>,
    #[validate(max_length(255))]
    pub lead_name: Option<String>,
    #[validate(email, max_length(255))]
    pub lead_email: Option<String>,
    #[validate(required, max_length(255))]
    pub subject: String,
    #[validate(required)]
    pub valid_until: Date,
    #[validate(min_value(0))]
    #[serde(default)]
    pub discount: i64,
    #[validate(required, min_items(1), max_items(100))]
    pub items: Vec<LineInput>,
    pub notes: Option<String>,
    pub terms: Option<String>,
}

impl QuoteForm {
    fn lines(&self) -> Vec<QuoteItem> {
        self.items
            .iter()
            .map(|line| QuoteItem {
                description: line.description.clone(),
                quantity: line.quantity,
                unit_amount: line.unit_amount,
                amount: line.unit_amount * i64::from(line.quantity),
            })
            .collect()
    }
}

pub async fn store(Valid(form): Valid<QuoteForm>) -> laravel::Result<Redirect> {
    if form.user_id.is_none() && form.lead_email.is_none() {
        invalid!(user_id => i18n::t("Choose a client or enter a lead's email address."));
    }

    let settings = settings::get().await?;
    let placeholder = numbers::placeholder();

    let id = db::query!(
        "INSERT INTO quotes (number, user_id, lead_name, lead_email, subject, valid_until, notes, terms)
         VALUES ({placeholder}, {form.user_id}, {form.lead_name}, {form.lead_email}, {form.subject}, {form.valid_until},
            {form.notes}, {form.terms}) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("quote id");

    numbers::assign("quotes", id, &settings.quote_prefix).await?;
    quotes::replace_items(id, &form.lines(), form.discount).await?;
    let key = keys::quote_key(id).await?;

    Ok(Redirect::to(format!("/admin/quotes/{key}")))
}

pub async fn show(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::quote(key).await?;
    let quote = quotes::find(id).await?.or_abort(404)?;
    let items = quotes::items(id).await?;
    let clients = super::clients_options().await?;

    Ok(inertia::render("Admin/Quotes/Form", props! { quote, items, clients }))
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<QuoteForm>) -> laravel::Result<Redirect> {
    let id = keys::quote(key).await?;
    let quote = quotes::find(id).await?.or_abort(404)?;

    if quote.invoice_id.is_some() {
        invalid!(subject => i18n::t("This quote has already been invoiced."));
    }

    db::query!(
        "UPDATE quotes SET user_id = {form.user_id}, lead_name = {form.lead_name}, lead_email = {form.lead_email},
            subject = {form.subject}, valid_until = {form.valid_until}, notes = {form.notes}, terms = {form.terms},
            updated_at = now()
         WHERE id = {id}"
    )
    .update()
    .await?;
    quotes::replace_items(id, &form.lines(), form.discount).await?;
    inertia::flash("success", i18n::t("Quote saved."))?;

    Ok(Redirect::to(format!("/admin/quotes/{key}")))
}

pub async fn destroy(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::quote(key).await?;
    db::query!("DELETE FROM quotes WHERE id = {id} AND invoice_id IS NULL")
        .delete()
        .await?;

    Ok(Redirect::to("/admin/quotes"))
}

pub async fn send(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::quote(key).await?;
    let quote = quotes::find(id).await?.or_abort(404)?;
    let settings = settings::get().await?;
    let email: Option<String> = match quote.user_id {
        Some(user_id) => {
            db::query!("SELECT email FROM users WHERE id = {user_id}")
                .scalar()
                .await?
        }
        None => quote.lead_email.clone(),
    };
    let email = email.or_abort(422)?;

    let locale = match quote.user_id {
        Some(user_id) => i18n::for_user(user_id).await?,
        None => settings.default_locale.clone(),
    };
    let pdf = pdfs::quote_attachment(&quote).await;
    let notice = i18n::using(&locale, || {
        let notice = Notice::new(i18n::t_with(
            "Quote :number: :subject",
            &[("number", &quote.number), ("subject", &quote.subject)],
        ))
        .line(i18n::t_with(
            ":company has prepared a quote for you.",
            &[("company", &settings.company_name)],
        ))
        .detail(i18n::t("Quote"), &quote.number)
        .detail(i18n::t("Total"), mail::money(quote.total, &settings.currency_symbol))
        .detail(i18n::t("Valid until"), quote.valid_until.to_string())
        .attach(pdf);

        if quote.user_id.is_some() {
            notice.action(
                i18n::t("Review and accept"),
                mail::url(&format!("/client/quotes/{key}")),
            )
        } else {
            notice.line(i18n::t(
                "Reply to this email to accept the quote and we'll set up your account.",
            ))
        }
    });

    notice.send_to(&email).await?;
    db::query!("UPDATE quotes SET status = 'sent', updated_at = now() WHERE id = {id} AND status = 'draft'")
        .update()
        .await?;
    inertia::flash(
        "success",
        i18n::t_with("Quote emailed to :email.", &[("email", &email)]),
    )?;

    Ok(Redirect::to(format!("/admin/quotes/{key}")))
}

pub async fn convert(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::quote(key).await?;
    let quote = quotes::find(id).await?.or_abort(404)?;

    if quote.user_id.is_none() {
        invalid!(user_id => i18n::t("Assign the quote to a client before invoicing it."));
    }

    let invoice = quotes::convert(&quote).await?;

    let key = keys::invoice_key(invoice.id).await?;

    Ok(Redirect::to(format!("/admin/invoices/{key}")))
}
