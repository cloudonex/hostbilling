use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

use super::Filters;

#[derive(Serialize, laravel::db::FromRow)]
pub struct AuditRow {
    pub id: i64,
    pub actor_id: Option<i64>,
    pub actor_name: String,
    pub actor_email: String,
    pub client_id: Option<i64>,
    pub client_name: Option<String>,
    pub client_uuid: Option<Uuid>,
    pub action: String,
    pub description: String,
    pub subject: Option<String>,
    pub detail: Option<String>,
    pub method: String,
    pub path: String,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: Timestamp,
}

/// The audit log, newest first. `status` narrows it to sign-ins or to work done while signed in as a client.
pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let search = filters.search();
    let scope = filters.status.clone();
    let (limit, offset) = (Filters::PER_PAGE, filters.offset());

    let entries = db::query!(
        "SELECT audit_logs.id, actor_id, actor_name, actor_email, client_id, client_name, c.uuid AS client_uuid, action,
            description, subject, detail, method, path, ip, user_agent, audit_logs.created_at
         FROM audit_logs LEFT JOIN users c ON c.id = audit_logs.client_id
         WHERE ({search}::text IS NULL OR actor_name ILIKE {search} OR actor_email ILIKE {search}
                OR client_name ILIKE {search} OR subject ILIKE {search} OR description ILIKE {search}
                OR detail ILIKE {search} OR path ILIKE {search} OR ip ILIKE {search})
           AND ({scope}::text IS NULL
                OR ({scope} = 'sign_ins' AND action LIKE 'auth.%')
                OR ({scope} = 'as_client' AND client_id IS NOT NULL))
         ORDER BY audit_logs.id DESC LIMIT {limit} OFFSET {offset}"
    )
    .select_as::<AuditRow>()
    .await?;
    let total: i64 = db::query!(
        "SELECT COUNT(*) FROM audit_logs
         WHERE ({search}::text IS NULL OR actor_name ILIKE {search} OR actor_email ILIKE {search}
                OR client_name ILIKE {search} OR subject ILIKE {search} OR description ILIKE {search}
                OR detail ILIKE {search} OR path ILIKE {search} OR ip ILIKE {search})
           AND ({scope}::text IS NULL
                OR ({scope} = 'sign_ins' AND action LIKE 'auth.%')
                OR ({scope} = 'as_client' AND client_id IS NOT NULL))"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    let meta = filters.meta(total);

    Ok(inertia::render("Admin/AuditLog", props! { entries, meta }))
}
