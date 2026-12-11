//! The admin header's search: clients, billing, domains and support in one box. Each staff member only
//! sees the kinds of record their role lets them open.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::User;
use crate::support::features;
use crate::support::permissions::Access;

/// Results shown per kind of record.
const PER_KIND: i64 = 5;

#[laravel::query]
pub struct SearchQuery {
    pub q: Option<String>,
}

#[derive(db::FromRow)]
pub struct Row {
    uuid: Uuid,
    title: String,
    subtitle: Option<String>,
    status: Option<String>,
    total: Option<i64>,
}

#[derive(Serialize)]
pub struct Hit {
    title: String,
    subtitle: Option<String>,
    status: Option<String>,
    total: Option<i64>,
    url: String,
}

#[derive(Serialize)]
pub struct Group {
    kind: &'static str,
    results: Vec<Hit>,
}

pub async fn index(
    Authenticated(me): Authenticated<User>,
    Query(query): Query<SearchQuery>,
) -> laravel::Result<Json<Vec<Group>>> {
    let text: String = query.q.unwrap_or_default().trim().chars().take(100).collect();
    if text.chars().count() < 2 {
        return Ok(Json(Vec::new()));
    }
    let access = Access::of(&me).await?;
    let features = features::get().await?;
    let like = format!("%{}%", escape_like(&text));
    let mut groups = Vec::new();

    if access.can("clients.view") || access.can("clients.manage") {
        let hits = db::query!(
            "SELECT uuid, name AS title, CONCAT_WS(' · ', email, company) AS subtitle, status, NULL::BIGINT AS total
             FROM users
             WHERE role = 'client' AND (name ILIKE {like} OR email ILIKE {like} OR company ILIKE {like} OR phone ILIKE {like})
             ORDER BY lower(name) = lower({text}) DESC, lower(email) = lower({text}) DESC, created_at DESC
             LIMIT {PER_KIND}"
        )
        .select_as::<Row>()
        .await?;
        push(&mut groups, "clients", hits, |key| format!("/admin/clients/{key}"));
    }
    if access.can("invoices.view") || access.can("invoices.manage") {
        let hits = db::query!(
            "SELECT i.uuid, i.number AS title, u.name AS subtitle, i.status, i.total
             FROM invoices i JOIN users u ON u.id = i.user_id
             WHERE i.number ILIKE {like} OR u.name ILIKE {like} OR u.email ILIKE {like} OR u.company ILIKE {like}
             ORDER BY i.number ILIKE {like} DESC, i.created_at DESC
             LIMIT {PER_KIND}"
        )
        .select_as::<Row>()
        .await?;
        push(&mut groups, "invoices", hits, |key| format!("/admin/invoices/{key}"));
    }
    if features.quotes && (access.can("quotes.view") || access.can("quotes.manage")) {
        let hits = db::query!(
            "SELECT q.uuid, q.number AS title, CONCAT_WS(' · ', COALESCE(u.name, q.lead_name, q.lead_email), q.subject) AS subtitle,
                q.status, q.total
             FROM quotes q LEFT JOIN users u ON u.id = q.user_id
             WHERE q.number ILIKE {like} OR q.subject ILIKE {like} OR q.lead_name ILIKE {like} OR q.lead_email ILIKE {like}
                OR u.name ILIKE {like} OR u.email ILIKE {like}
             ORDER BY q.number ILIKE {like} DESC, q.created_at DESC
             LIMIT {PER_KIND}"
        )
        .select_as::<Row>()
        .await?;
        push(&mut groups, "quotes", hits, |key| format!("/admin/quotes/{key}"));
    }
    if access.can("orders.view") || access.can("orders.manage") {
        let hits = db::query!(
            "SELECT o.uuid, o.number AS title, u.name AS subtitle, o.status, o.total
             FROM orders o JOIN users u ON u.id = o.user_id
             WHERE o.number ILIKE {like} OR u.name ILIKE {like} OR u.email ILIKE {like}
             ORDER BY o.number ILIKE {like} DESC, o.created_at DESC
             LIMIT {PER_KIND}"
        )
        .select_as::<Row>()
        .await?;
        push(&mut groups, "orders", hits, |key| format!("/admin/orders/{key}"));
    }
    if access.can("services.view") || access.can("services.manage") {
        let hits = db::query!(
            "SELECT s.uuid, CONCAT_WS(' — ', p.name, s.domain) AS title, u.name AS subtitle, s.status, NULL::BIGINT AS total
             FROM services s JOIN users u ON u.id = s.user_id JOIN products p ON p.id = s.product_id
             WHERE s.domain ILIKE {like} OR s.username ILIKE {like} OR s.dedicated_ip ILIKE {like} OR p.name ILIKE {like}
                OR u.name ILIKE {like}
             ORDER BY s.domain ILIKE {like} DESC, s.created_at DESC
             LIMIT {PER_KIND}"
        )
        .select_as::<Row>()
        .await?;
        push(&mut groups, "services", hits, |key| format!("/admin/services/{key}"));
    }
    if access.can("domains.view") || access.can("domains.manage") {
        let hits = db::query!(
            "SELECT d.uuid, d.name AS title, u.name AS subtitle, d.status, NULL::BIGINT AS total
             FROM domains d JOIN users u ON u.id = d.user_id
             WHERE d.name ILIKE {like} OR u.name ILIKE {like}
             ORDER BY lower(d.name) = lower({text}) DESC, d.name ILIKE {like} DESC, d.created_at DESC
             LIMIT {PER_KIND}"
        )
        .select_as::<Row>()
        .await?;
        push(&mut groups, "domains", hits, |key| format!("/admin/domains/{key}"));
    }
    if features.tickets && (access.can("tickets.view") || access.can("tickets.manage")) {
        let hits = db::query!(
            "SELECT t.uuid, CONCAT(t.number, ' · ', t.subject) AS title, u.name AS subtitle, t.status, NULL::BIGINT AS total
             FROM tickets t JOIN users u ON u.id = t.user_id
             WHERE t.number ILIKE {like} OR t.subject ILIKE {like} OR u.name ILIKE {like} OR u.email ILIKE {like}
             ORDER BY t.number ILIKE {like} DESC, t.last_reply_at DESC
             LIMIT {PER_KIND}"
        )
        .select_as::<Row>()
        .await?;
        push(&mut groups, "tickets", hits, |key| format!("/admin/tickets/{key}"));
    }
    if features.help && access.can("help.manage") {
        let hits = db::query!(
            "SELECT uuid, title, NULL::TEXT AS subtitle, CASE WHEN published THEN 'published' ELSE 'draft' END AS status,
                NULL::BIGINT AS total
             FROM help_articles WHERE title ILIKE {like}
             ORDER BY updated_at DESC LIMIT {PER_KIND}"
        )
        .select_as::<Row>()
        .await?;
        push(&mut groups, "articles", hits, |key| {
            format!("/admin/help-articles/{key}/edit")
        });
    }

    Ok(Json(groups))
}

fn push(groups: &mut Vec<Group>, kind: &'static str, rows: Vec<Row>, url: impl Fn(Uuid) -> String) {
    if rows.is_empty() {
        return;
    }
    let results = rows
        .into_iter()
        .map(|row| Hit {
            url: url(row.uuid),
            title: row.title,
            subtitle: row.subtitle.filter(|text| !text.is_empty()),
            status: row.status,
            total: row.total,
        })
        .collect();
    groups.push(Group { kind, results });
}

/// `%` and `_` typed in the box are searched for as themselves.
fn escape_like(text: &str) -> String {
    text.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}
