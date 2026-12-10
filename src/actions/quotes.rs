use laravel::db;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::invoices::{self, Invoice, NewItem};
use crate::models::User;
use crate::support::tax;

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Quote {
    pub id: i64,
    pub uuid: Uuid,
    pub invoice_uuid: Option<Uuid>,
    pub number: String,
    pub user_id: Option<i64>,
    pub lead_name: Option<String>,
    pub lead_email: Option<String>,
    pub subject: String,
    pub status: String,
    pub valid_until: Date,
    pub subtotal: i64,
    pub discount: i64,
    pub tax_rate: i32,
    pub tax: i64,
    pub taxes: serde_json::Value,
    pub tax_note: Option<String>,
    pub tax_inclusive: bool,
    pub seller_tax_id: Option<String>,
    pub customer_tax_id: Option<String>,
    pub total: i64,
    pub notes: Option<String>,
    pub terms: Option<String>,
    pub invoice_id: Option<i64>,
    pub created_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, serde::Deserialize, db::FromRow)]
pub struct QuoteItem {
    pub description: String,
    pub quantity: i32,
    pub unit_amount: i64,
    pub amount: i64,
}

pub async fn find(id: i64) -> laravel::Result<Option<Quote>> {
    db::query!(
        "SELECT q.*, i.uuid AS invoice_uuid FROM quotes q LEFT JOIN invoices i ON i.id = q.invoice_id WHERE q.id = {id}"
    )
    .select_one_as()
    .await
}

pub async fn items(id: i64) -> laravel::Result<Vec<QuoteItem>> {
    db::query!(
        "SELECT description, quantity, unit_amount, amount FROM quote_items WHERE quote_id = {id} ORDER BY sort, id"
    )
    .select_as()
    .await
}

pub async fn replace_items(id: i64, items: &[QuoteItem], discount: i64) -> laravel::Result<()> {
    db::query!("DELETE FROM quote_items WHERE quote_id = {id}")
        .delete()
        .await?;

    for (sort, item) in items.iter().enumerate() {
        let sort = sort as i32;
        let amount = item.unit_amount * i64::from(item.quantity);

        db::query!(
            "INSERT INTO quote_items (quote_id, description, quantity, unit_amount, amount, sort)
             VALUES ({id}, {item.description}, {item.quantity}, {item.unit_amount}, {amount}, {sort})"
        )
        .insert()
        .await?;
    }

    // Taxed for the client as they are now; a quote for a lead is taxed as if they were local.
    let user_id: Option<i64> = db::query!("SELECT user_id FROM quotes WHERE id = {id} AND user_id IS NOT NULL")
        .scalar()
        .await?;
    let client = match user_id {
        Some(user_id) => User::find(user_id as u64).await?,
        None => None,
    };
    let customer = client.as_ref().map(tax::Customer::of).unwrap_or_default();
    let tax_settings = tax::settings().await?;
    let plan = tax::plan(&tax_settings, &customer);
    let seller_tax_id = Some(tax_settings.registration_number.clone()).filter(|id| !id.is_empty());
    let customer_tax_id = client.and_then(|client| client.tax_id);

    let subtotal: i64 = items
        .iter()
        .map(|item| item.unit_amount * i64::from(item.quantity))
        .sum();
    let discount = discount.min(subtotal);
    let net = subtotal - discount;
    let totals = tax::totals(&plan.lines, net, net, plan.inclusive);
    let taxes = serde_json::to_value(&totals.lines)?;

    db::query!(
        "UPDATE quotes SET subtotal = {subtotal}, discount = {discount}, tax = {totals.tax}, taxes = {taxes},
            tax_note = {plan.note}, tax_inclusive = {plan.inclusive}, seller_tax_id = {seller_tax_id},
            customer_tax_id = {customer_tax_id}, total = {totals.total}, updated_at = now()
         WHERE id = {id}"
    )
    .update()
    .await?;

    Ok(())
}

/// Bills an accepted quote: its lines become an invoice for the quote's client.
pub async fn convert(quote: &Quote) -> laravel::Result<Invoice> {
    if let Some(invoice_id) = quote.invoice_id
        && let Some(invoice) = invoices::find(invoice_id).await?
    {
        return Ok(invoice);
    }

    let user_id = quote
        .user_id
        .ok_or_else(|| laravel::Error::msg("Assign the quote to a client first."))?;
    let mut new_items: Vec<NewItem> = items(quote.id)
        .await?
        .into_iter()
        .map(|item| {
            let mut new = NewItem::manual(item.description, item.unit_amount);
            new.quantity = item.quantity;
            new
        })
        .collect();

    if quote.discount > 0 {
        new_items.push(NewItem::manual("Discount", -quote.discount).related("discount", quote.id));
    }

    let invoice = invoices::create(user_id, new_items, None, Some(format!("Quote {}", quote.number))).await?;

    db::query!(
        "UPDATE quotes SET invoice_id = {invoice.id}, status = 'invoiced', updated_at = now() WHERE id = {quote.id}"
    )
    .update()
    .await?;

    Ok(invoice)
}
