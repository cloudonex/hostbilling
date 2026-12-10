use laravel::db;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::Serialize;

use crate::actions::{activity, affiliates, invoice_pdfs, provisioning};
use crate::mail::{self, Notice};
use crate::models::User;
use crate::support::i18n;
use crate::support::{numbers, settings, tax};

#[derive(Clone, Debug)]
pub struct NewItem {
    pub description: String,
    pub quantity: i32,
    pub unit_amount: i64,
    pub related_kind: &'static str,
    pub related_id: Option<i64>,
    pub period_start: Option<Date>,
    pub period_end: Option<Date>,
    pub taxed: bool,
}

impl NewItem {
    pub fn manual(description: impl Into<String>, amount: i64) -> Self {
        Self {
            description: description.into(),
            quantity: 1,
            unit_amount: amount,
            related_kind: "manual",
            related_id: None,
            period_start: None,
            period_end: None,
            taxed: true,
        }
    }

    /// Account credit is taxed when it's spent, not when it's bought.
    pub fn untaxed(mut self) -> Self {
        self.taxed = false;
        self
    }

    pub fn related(mut self, kind: &'static str, id: i64) -> Self {
        self.related_kind = kind;
        self.related_id = Some(id);
        self
    }

    pub fn period(mut self, start: Date, end: Date) -> Self {
        self.period_start = Some(start);
        self.period_end = Some(end);
        self
    }
}

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Invoice {
    pub id: i64,
    pub uuid: Uuid,
    pub number: String,
    pub user_id: i64,
    pub status: String,
    pub issue_date: Date,
    pub due_date: Date,
    pub paid_at: Option<Timestamp>,
    pub subtotal: i64,
    pub discount: i64,
    pub tax_rate: i32,
    pub tax: i64,
    /// Each tax: name, rate and amount; see `support::tax::Line`.
    pub taxes: serde_json::Value,
    pub tax_note: Option<String>,
    pub tax_inclusive: bool,
    pub seller_tax_id: Option<String>,
    pub customer_tax_id: Option<String>,
    pub total: i64,
    pub amount_paid: i64,
    pub currency: String,
    pub notes: Option<String>,
    pub created_at: Timestamp,
}

impl Invoice {
    pub fn balance(&self) -> i64 {
        (self.total - self.amount_paid).max(0)
    }
}

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Item {
    pub id: i64,
    pub invoice_id: i64,
    pub description: String,
    pub quantity: i32,
    pub unit_amount: i64,
    pub amount: i64,
    pub related_kind: String,
    pub related_id: Option<i64>,
    pub period_start: Option<Date>,
    pub period_end: Option<Date>,
}

pub async fn find(id: i64) -> laravel::Result<Option<Invoice>> {
    db::query!("SELECT * FROM invoices WHERE id = {id}")
        .select_one_as()
        .await
}

pub async fn items(invoice_id: i64) -> laravel::Result<Vec<Item>> {
    db::query!("SELECT * FROM invoice_items WHERE invoice_id = {invoice_id} ORDER BY sort, id")
        .select_as()
        .await
}

pub async fn create(
    user_id: i64,
    items: Vec<NewItem>,
    due_date: Option<Date>,
    notes: Option<String>,
) -> laravel::Result<Invoice> {
    let settings = settings::get().await?;
    let today = laravel::time::today();
    let due_date = due_date.unwrap_or_else(|| today.plus(settings.invoice_due_days.days()));
    let placeholder = numbers::placeholder();
    let client = User::find(user_id as u64)
        .await?
        .ok_or_else(|| laravel::Error::msg("invoice for a missing client"))?;
    let tax_settings = tax::settings().await?;
    let plan = tax::plan(&tax_settings, &tax::Customer::of(&client));
    let taxes = serde_json::to_value(&plan.lines)?;
    let seller_tax_id = Some(tax_settings.registration_number.clone()).filter(|id| !id.is_empty());

    let id = db::query!(
        "INSERT INTO invoices (number, user_id, issue_date, due_date, currency, notes, taxes, tax_note, tax_inclusive,
            seller_tax_id, customer_tax_id)
         VALUES ({placeholder}, {user_id}, {today}, {due_date}, {settings.currency}, {notes}, {taxes}, {plan.note},
            {plan.inclusive}, {seller_tax_id}, {client.tax_id}) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("invoice id");

    for (sort, item) in items.iter().enumerate() {
        add_item(id, item, sort as i32).await?;
    }

    numbers::assign("invoices", id, &settings.invoice_prefix).await?;
    recalculate(id).await?;

    Ok(find(id).await?.expect("invoice exists"))
}

pub async fn add_item(invoice_id: i64, item: &NewItem, sort: i32) -> laravel::Result<()> {
    let amount = item.unit_amount * i64::from(item.quantity);

    db::query!(
        "INSERT INTO invoice_items (invoice_id, description, quantity, unit_amount, amount, related_kind, related_id,
            period_start, period_end, sort, taxed)
         VALUES ({invoice_id}, {item.description}, {item.quantity}, {item.unit_amount}, {amount}, {item.related_kind},
            {item.related_id}, {item.period_start}, {item.period_end}, {sort}, {item.taxed})"
    )
    .insert()
    .await?;

    Ok(())
}

/// Totals an invoice from its lines, with the taxes it was created with.
pub async fn recalculate(id: i64) -> laravel::Result<()> {
    let row = db::query!(
        "SELECT
            COALESCE(SUM(amount) FILTER (WHERE amount >= 0), 0)::bigint AS subtotal,
            COALESCE(-SUM(amount) FILTER (WHERE amount < 0), 0)::bigint AS discount,
            COALESCE(SUM(amount) FILTER (WHERE taxed), 0)::bigint AS taxable,
            (SELECT taxes FROM invoices WHERE id = {id}) AS taxes,
            (SELECT tax_inclusive FROM invoices WHERE id = {id}) AS inclusive
         FROM invoice_items WHERE invoice_id = {id}"
    )
    .select_one()
    .await?
    .expect("one row");
    let subtotal: i64 = row.try_get("subtotal")?;
    let discount: i64 = row.try_get("discount")?;
    let lines: Vec<tax::Line> = serde_json::from_value(row.try_get("taxes")?)?;
    let totals = tax::totals(
        &lines,
        subtotal - discount,
        row.try_get("taxable")?,
        row.try_get("inclusive")?,
    );
    let taxes = serde_json::to_value(&totals.lines)?;

    db::query!(
        "UPDATE invoices SET subtotal = {subtotal}, discount = {discount}, tax = {totals.tax}, taxes = {taxes},
            total = {totals.total}, updated_at = now()
         WHERE id = {id}"
    )
    .update()
    .await?;

    Ok(())
}

/// Records a payment once per gateway reference; returns whether this payment settled the invoice...
pub async fn apply_payment(
    invoice_id: i64,
    gateway: &str,
    reference: Option<&str>,
    amount: i64,
    fee: i64,
    notes: Option<&str>,
) -> laravel::Result<bool> {
    let settled = db::transaction(async |tx| {
        let invoice = db::query!(tx, "SELECT * FROM invoices WHERE id = {invoice_id} FOR UPDATE")
            .select_one_as::<Invoice>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        let inserted = db::query!(
            tx,
            "INSERT INTO payments (invoice_id, user_id, gateway, reference, amount, fee, currency, notes)
             VALUES ({invoice_id}, {invoice.user_id}, {gateway}, {reference}, {amount}, {fee}, {invoice.currency}, {notes})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;

        if inserted.rows_affected() == 0 {
            return Ok(false);
        }

        let paid = invoice.amount_paid + amount;
        let settles = invoice.status == "unpaid" && paid >= invoice.total;

        db::query!(
            tx,
            "UPDATE invoices SET amount_paid = {paid},
                status = CASE WHEN {settles} THEN 'paid' ELSE status END,
                paid_at = CASE WHEN {settles} THEN now() ELSE paid_at END,
                updated_at = now()
             WHERE id = {invoice_id}"
        )
        .update()
        .await?;

        if settles {
            fulfil(invoice_id).await?;
        }

        Ok(settles)
    })
    .await?;

    if settled {
        notify_paid(invoice_id).await?;
    }

    Ok(settled)
}

/// Pays as much of an invoice as the client's account credit covers.
pub async fn apply_credit(invoice_id: i64) -> laravel::Result<bool> {
    let Some(invoice) = find(invoice_id).await? else {
        return Ok(false);
    };
    let credit: i64 = db::query!("SELECT credit FROM users WHERE id = {invoice.user_id}")
        .scalar()
        .await?
        .unwrap_or(0);
    let amount = credit.min(invoice.balance());

    if amount <= 0 || invoice.status != "unpaid" {
        return Ok(false);
    }

    db::query!("UPDATE users SET credit = credit - {amount} WHERE id = {invoice.user_id}")
        .update()
        .await?;

    let reference = format!("credit-{}-{}", invoice.id, laravel::str::ulid());

    apply_payment(
        invoice.id,
        "credit",
        Some(&reference),
        amount,
        0,
        Some("Account credit"),
    )
    .await
}

/// What a settled invoice pays for: service terms, domain terms, account credit and affiliate commission.
async fn fulfil(invoice_id: i64) -> laravel::Result<()> {
    for item in items(invoice_id).await? {
        let Some(related_id) = item.related_id else {
            continue;
        };

        match item.related_kind.as_str() {
            "service" => provisioning::service_paid(related_id, item.period_end).await?,
            "domain" => provisioning::domain_paid(related_id, item.period_end).await?,
            "addfunds" => {
                db::query!("UPDATE users SET credit = credit + {item.amount} WHERE id = {related_id}")
                    .update()
                    .await?;
            }
            _ => {}
        }
    }

    let order_id: Option<i64> = db::query!("SELECT id FROM orders WHERE invoice_id = {invoice_id}")
        .scalar()
        .await?;

    if let Some(order_id) = order_id {
        affiliates::approve_for_order(order_id).await?;
    }

    Ok(())
}

async fn notify_paid(invoice_id: i64) -> laravel::Result<()> {
    let settings = settings::get().await?;
    let Some(invoice) = find(invoice_id).await? else {
        return Ok(());
    };
    let email: String = db::query!("SELECT email FROM users WHERE id = {invoice.user_id}")
        .scalar()
        .await?
        .unwrap_or_default();

    activity::log(
        Some(invoice.user_id),
        None,
        "invoice.paid",
        &format!("Invoice {} paid", invoice.number),
    )
    .await?;

    let pdf = invoice_pdfs::attachment(&invoice).await;
    let locale = i18n::for_user(invoice.user_id).await?;
    let notice = i18n::using(&locale, || {
        Notice::new(i18n::t_with(
            "Payment received for invoice :number",
            &[("number", &invoice.number)],
        ))
        .line(i18n::t("Thank you, we've received your payment."))
        .detail(i18n::t("Invoice"), &invoice.number)
        .detail(i18n::t("Amount"), mail::money(invoice.total, &settings.currency_symbol))
        .action(
            i18n::t("View invoice"),
            mail::url(&format!("/client/invoices/{}", invoice.uuid)),
        )
        .attach(pdf)
    });

    notice.send_to(&email).await
}

pub async fn notify_created(invoice: &Invoice) -> laravel::Result<()> {
    let settings = settings::get().await?;
    let email: String = db::query!("SELECT email FROM users WHERE id = {invoice.user_id}")
        .scalar()
        .await?
        .unwrap_or_default();

    let pdf = invoice_pdfs::attachment(invoice).await;
    let locale = i18n::for_user(invoice.user_id).await?;
    let notice = i18n::using(&locale, || {
        Notice::new(i18n::t_with("Invoice :number is ready", &[("number", &invoice.number)]))
            .line(i18n::t("A new invoice has been generated for your account."))
            .detail(i18n::t("Invoice"), &invoice.number)
            .detail(
                i18n::t("Amount due"),
                mail::money(invoice.balance(), &settings.currency_symbol),
            )
            .detail(i18n::t("Due date"), invoice.due_date.to_string())
            .action(
                i18n::t("Pay invoice"),
                mail::url(&format!("/client/invoices/{}", invoice.uuid)),
            )
            .attach(pdf)
    });

    notice.send_to(&email).await
}
