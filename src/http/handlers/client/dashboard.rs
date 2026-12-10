use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::str::Uuid;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::User;

#[derive(Serialize, db::FromRow)]
pub struct ServiceRow {
    pub id: i64,
    pub uuid: Uuid,
    pub product: String,
    pub kind: String,
    pub domain: Option<String>,
    pub status: String,
    pub billing_cycle: String,
    pub recurring_amount: i64,
    pub next_due_date: Option<Date>,
}

#[derive(Serialize, db::FromRow)]
pub struct InvoiceRow {
    pub id: i64,
    pub uuid: Uuid,
    pub number: String,
    pub status: String,
    pub issue_date: Date,
    pub due_date: Date,
    pub total: i64,
    pub amount_paid: i64,
}

#[derive(Serialize, db::FromRow)]
pub struct DomainRow {
    pub id: i64,
    pub uuid: Uuid,
    pub name: String,
    pub status: String,
    pub kind: String,
    pub expiry_date: Option<Date>,
    pub next_due_date: Option<Date>,
    pub auto_renew: bool,
    pub recurring_amount: i64,
    pub billing_cycle: String,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let user_id = user.id as i64;
    let services = services(user_id, Some(5)).await?;
    let invoices = db::query!(
        "SELECT id, uuid, number, status, issue_date, due_date, total, amount_paid FROM invoices
         WHERE user_id = {user_id} AND status = 'unpaid' ORDER BY due_date"
    )
    .select_as::<InvoiceRow>()
    .await?;
    let domains = db::query!(
        "SELECT id, uuid, name, status, kind, expiry_date, next_due_date, auto_renew, recurring_amount, billing_cycle FROM domains
         WHERE user_id = {user_id} AND status IN ('active', 'pending') ORDER BY expiry_date NULLS LAST LIMIT 5"
    )
    .select_as::<DomainRow>()
    .await?;
    let row = db::query!(
        "SELECT
            (SELECT COUNT(*) FROM services WHERE user_id = {user_id} AND status = 'active') AS services,
            (SELECT COUNT(*) FROM domains WHERE user_id = {user_id} AND status = 'active') AS domains,
            (SELECT COALESCE(SUM(total - amount_paid), 0) FROM invoices WHERE user_id = {user_id} AND status = 'unpaid')::bigint AS due,
            (SELECT COUNT(*) FROM quotes WHERE user_id = {user_id} AND status = 'sent') AS quotes"
    )
    .select_one()
    .await?
    .expect("one row");
    let stats = serde_json::json!({
        "services": row.try_get::<i64>("services")?,
        "domains": row.try_get::<i64>("domains")?,
        "due": row.try_get::<i64>("due")?,
        "quotes": row.try_get::<i64>("quotes")?,
        "credit": user.credit,
    });

    Ok(inertia::render(
        "Client/Dashboard",
        props! { stats, services, invoices, domains },
    ))
}

pub async fn services(user_id: i64, limit: Option<i64>) -> laravel::Result<Vec<ServiceRow>> {
    let limit = limit.unwrap_or(500);

    db::query!(
        "SELECT s.id, s.uuid, p.name AS product, p.kind, s.domain, s.status, s.billing_cycle, s.recurring_amount, s.next_due_date
         FROM services s JOIN products p ON p.id = s.product_id
         WHERE s.user_id = {user_id}
         ORDER BY CASE s.status WHEN 'active' THEN 0 WHEN 'pending' THEN 1 WHEN 'suspended' THEN 2 ELSE 3 END, s.id DESC
         LIMIT {limit}"
    )
    .select_as()
    .await
}
