use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::User;
use crate::support::permissions;

#[derive(Serialize, db::FromRow)]
struct DayRevenue {
    day: Date,
    amount: i64,
}

#[derive(Serialize, db::FromRow)]
pub struct OrderRow {
    pub id: i64,
    pub uuid: Uuid,
    pub user_uuid: Uuid,
    pub number: String,
    pub client: String,
    pub user_id: i64,
    pub status: String,
    pub total: i64,
    pub invoice_status: Option<String>,
    pub payment_method: Option<String>,
    pub created_at: Timestamp,
}

#[derive(Serialize, db::FromRow)]
struct Activity {
    id: i64,
    action: String,
    description: String,
    client: Option<String>,
    created_at: Timestamp,
}

#[derive(Serialize, db::FromRow)]
struct Attention {
    id: i64,
    uuid: Uuid,
    kind: String,
    title: String,
    client: String,
    note: Option<String>,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    // Revenue is for staff who handle billing.
    let finances = permissions::Access::of(&user).await?.can("invoices.view");
    let row = db::query!(
        "SELECT
            (SELECT COALESCE(SUM(amount), 0) FROM payments WHERE gateway <> 'credit' AND created_at >= date_trunc('month', now()))::bigint AS month_revenue,
            (SELECT COALESCE(SUM(amount), 0) FROM payments WHERE gateway <> 'credit' AND created_at >= date_trunc('month', now()) - interval '1 month' AND created_at < date_trunc('month', now()))::bigint AS last_month_revenue,
            (SELECT COUNT(*) FROM orders WHERE status = 'pending') AS pending_orders,
            (SELECT COUNT(*) FROM invoices WHERE status = 'unpaid') AS unpaid_invoices,
            (SELECT COALESCE(SUM(total - amount_paid), 0) FROM invoices WHERE status = 'unpaid')::bigint AS unpaid_total,
            (SELECT COUNT(*) FROM invoices WHERE status = 'unpaid' AND due_date < CURRENT_DATE) AS overdue_invoices,
            (SELECT COUNT(*) FROM services WHERE status = 'active') AS active_services,
            (SELECT COUNT(*) FROM domains WHERE status = 'active') AS active_domains,
            (SELECT COUNT(*) FROM users WHERE role = 'client') AS clients,
            (SELECT COALESCE(SUM(CASE billing_cycle WHEN 'monthly' THEN recurring_amount WHEN 'quarterly' THEN recurring_amount / 3
                WHEN 'semiannually' THEN recurring_amount / 6 WHEN 'annually' THEN recurring_amount / 12
                WHEN 'biennially' THEN recurring_amount / 24 WHEN 'triennially' THEN recurring_amount / 36
                ELSE recurring_amount / 48 END), 0) FROM services WHERE status = 'active')::bigint AS mrr"
    )
    .select_one()
    .await?
    .expect("one row");

    let mut stats = serde_json::json!({
        "month_revenue": row.try_get::<i64>("month_revenue")?,
        "last_month_revenue": row.try_get::<i64>("last_month_revenue")?,
        "pending_orders": row.try_get::<i64>("pending_orders")?,
        "unpaid_invoices": row.try_get::<i64>("unpaid_invoices")?,
        "unpaid_total": row.try_get::<i64>("unpaid_total")?,
        "overdue_invoices": row.try_get::<i64>("overdue_invoices")?,
        "active_services": row.try_get::<i64>("active_services")?,
        "active_domains": row.try_get::<i64>("active_domains")?,
        "clients": row.try_get::<i64>("clients")?,
        "mrr": row.try_get::<i64>("mrr")?,
    });

    if !finances {
        for figure in ["month_revenue", "last_month_revenue", "unpaid_total", "mrr"] {
            stats[figure] = 0.into();
        }
    }

    let mut revenue = db::query!(
        "SELECT d::date AS day, COALESCE(SUM(p.amount), 0)::bigint AS amount
         FROM generate_series(CURRENT_DATE - 29, CURRENT_DATE, interval '1 day') d
         LEFT JOIN payments p ON p.created_at::date = d::date AND p.gateway <> 'credit'
         GROUP BY d ORDER BY d"
    )
    .select_as::<DayRevenue>()
    .await?;
    if !finances {
        revenue.clear();
    }

    let orders = recent_orders(None, 8, 0).await?;

    let attention = db::query!(
        "SELECT s.id, s.uuid, 'setup' AS kind, p.name || COALESCE(' - ' || s.domain, '') AS title, u.name AS client, NULL::text AS note
         FROM services s JOIN products p ON p.id = s.product_id JOIN users u ON u.id = s.user_id
         WHERE s.status = 'pending' AND EXISTS (
            SELECT 1 FROM invoice_items ii JOIN invoices i ON i.id = ii.invoice_id
            WHERE ii.related_kind = 'service' AND ii.related_id = s.id AND i.status = 'paid')
         UNION ALL
         SELECT d.id, d.uuid, 'domain', d.name, u.name, d.kind
         FROM domains d JOIN users u ON u.id = d.user_id
         WHERE d.status = 'pending' AND EXISTS (
            SELECT 1 FROM invoice_items ii JOIN invoices i ON i.id = ii.invoice_id
            WHERE ii.related_kind = 'domain' AND ii.related_id = d.id AND i.status = 'paid')
         UNION ALL
         SELECT s.id, s.uuid, 'cancellation', p.name || COALESCE(' - ' || s.domain, ''), u.name, s.cancel_reason
         FROM services s JOIN products p ON p.id = s.product_id JOIN users u ON u.id = s.user_id
         WHERE s.cancel_requested_at IS NOT NULL AND s.status IN ('active', 'suspended')
         LIMIT 20"
    )
    .select_as::<Attention>()
    .await?;

    let activity = db::query!(
        "SELECT a.id, a.action, a.description, u.name AS client, a.created_at
         FROM activity_log a LEFT JOIN users u ON u.id = a.user_id ORDER BY a.id DESC LIMIT 12"
    )
    .select_as::<Activity>()
    .await?;

    Ok(inertia::render(
        "Admin/Dashboard",
        props! { stats, revenue, finances, orders, attention, activity },
    ))
}

pub async fn recent_orders(status: Option<&str>, limit: i64, offset: i64) -> laravel::Result<Vec<OrderRow>> {
    db::query!(
        "SELECT o.id, o.uuid, o.number, u.name AS client, o.user_id, u.uuid AS user_uuid, o.status, o.total, i.status AS invoice_status,
            o.payment_method, o.created_at
         FROM orders o JOIN users u ON u.id = o.user_id LEFT JOIN invoices i ON i.id = o.invoice_id
         WHERE ({status}::text IS NULL OR o.status = {status})
         ORDER BY o.id DESC LIMIT {limit} OFFSET {offset}"
    )
    .select_as()
    .await
}
