//! The support desk: every client's tickets, with notes only staff see.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::tickets::{self, NewTicket, Post, Ticket};
use crate::models::User;
use crate::support::{i18n, keys};

#[laravel::query]
pub struct TicketFilters {
    pub q: Option<String>,
    pub status: Option<String>,
    pub department: Option<i64>,
    /// `me`, `unassigned`, or a member of staff's id.
    pub assigned: Option<String>,
    pub client: Option<Uuid>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: i64,
}

#[derive(Serialize, db::FromRow)]
pub struct TicketRow {
    pub uuid: Uuid,
    pub number: String,
    pub subject: String,
    pub department: String,
    pub client: String,
    pub client_company: Option<String>,
    pub status: String,
    pub priority: String,
    pub assignee: Option<String>,
    pub last_reply_at: Timestamp,
}

#[derive(Serialize, db::FromRow)]
pub struct StaffOption {
    pub id: i64,
    pub name: String,
}

const PER_PAGE: i64 = 25;

/// Tickets waiting on staff first, most urgent first, then by how long they have waited.
pub async fn index(
    Authenticated(me): Authenticated<User>,
    Query(filters): Query<TicketFilters>,
) -> laravel::Result<Page> {
    let search = filters
        .q
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(|q| format!("%{q}%"));
    let status = filters
        .status
        .clone()
        .filter(|status| status == "awaiting" || tickets::STATUSES.contains(&status.as_str()));
    let department = filters.department;
    let me_id = me.id as i64;
    let (assignee, unassigned) = match filters.assigned.as_deref() {
        Some("me") => (Some(me_id), false),
        Some("unassigned") => (None, true),
        Some(id) => (id.parse::<i64>().ok(), false),
        None => (None, false),
    };
    let client = match filters.client {
        Some(key) => Some(keys::client(key).await?),
        None => None,
    };
    let offset = (filters.page - 1) * PER_PAGE;

    let rows = db::query!(
        "SELECT t.uuid, t.number, t.subject, d.name AS department, u.name AS client, u.company AS client_company,
            t.status, t.priority, a.name AS assignee, t.last_reply_at
         FROM tickets t
         JOIN ticket_departments d ON d.id = t.department_id
         JOIN users u ON u.id = t.user_id
         LEFT JOIN users a ON a.id = t.assigned_to
         WHERE ({search}::text IS NULL OR t.subject ILIKE {search} OR t.number ILIKE {search}
                OR u.name ILIKE {search} OR u.email ILIKE {search})
           AND ({status}::text IS NULL OR t.status = {status}
                OR ({status} = 'awaiting' AND t.status IN ('open', 'customer_reply')))
           AND ({department}::bigint IS NULL OR t.department_id = {department})
           AND ({assignee}::bigint IS NULL OR t.assigned_to = {assignee})
           AND (NOT {unassigned} OR t.assigned_to IS NULL)
           AND ({client}::bigint IS NULL OR t.user_id = {client})
         ORDER BY t.status IN ('open', 'customer_reply') DESC, t.status = 'closed',
            CASE t.priority WHEN 'urgent' THEN 0 WHEN 'high' THEN 1 WHEN 'medium' THEN 2 ELSE 3 END,
            CASE WHEN t.status IN ('open', 'customer_reply') THEN t.last_reply_at END ASC,
            t.last_reply_at DESC
         LIMIT {PER_PAGE} OFFSET {offset}"
    )
    .select_as::<TicketRow>()
    .await?;
    let total: i64 = db::query!(
        "SELECT COUNT(*) FROM tickets t JOIN users u ON u.id = t.user_id
         WHERE ({search}::text IS NULL OR t.subject ILIKE {search} OR t.number ILIKE {search}
                OR u.name ILIKE {search} OR u.email ILIKE {search})
           AND ({status}::text IS NULL OR t.status = {status}
                OR ({status} = 'awaiting' AND t.status IN ('open', 'customer_reply')))
           AND ({department}::bigint IS NULL OR t.department_id = {department})
           AND ({assignee}::bigint IS NULL OR t.assigned_to = {assignee})
           AND (NOT {unassigned} OR t.assigned_to IS NULL)
           AND ({client}::bigint IS NULL OR t.user_id = {client})"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    let counts: Vec<(String, i64)> = db::query!("SELECT status, COUNT(*) FROM tickets GROUP BY status")
        .select_as()
        .await?;
    let counts: serde_json::Map<String, serde_json::Value> = counts
        .into_iter()
        .map(|(status, count)| (status, count.into()))
        .collect();

    let meta = serde_json::json!({
        "q": filters.q,
        "status": filters.status,
        "department": filters.department,
        "assigned": filters.assigned,
        "client": filters.client,
        "page": filters.page,
        "per_page": PER_PAGE,
        "total": total,
        "pages": ((total + PER_PAGE - 1) / PER_PAGE).max(1),
    });
    let departments = tickets::departments(true).await?;
    let staff = staff_options().await?;

    Ok(inertia::render(
        "Admin/Tickets/Index",
        props! { tickets => rows, meta, counts, departments, staff },
    ))
}

#[laravel::query]
pub struct NewTicketQuery {
    pub client: Option<Uuid>,
}

pub async fn create(Query(query): Query<NewTicketQuery>) -> laravel::Result<Page> {
    let clients = super::clients_options().await?;
    let client_id = match query.client {
        Some(key) => Some(keys::client(key).await?),
        None => None,
    };
    let related = match client_id {
        Some(id) => tickets::related_options(id).await?,
        None => Vec::new(),
    };
    let departments = tickets::departments(true).await?;

    Ok(inertia::render(
        "Admin/Tickets/Create",
        props! { clients, client_id, related, departments, max_files => tickets::MAX_FILES, max_mb => tickets::MAX_FILE_MB },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct OpenTicket {
    pub client_id: i64,
    pub department_id: i64,
    #[validate(required, max_length(200))]
    pub subject: String,
    #[validate(required, one_of("low", "medium", "high", "urgent"))]
    pub priority: String,
    pub related: Option<Uuid>,
    #[validate(required, max_length(20000))]
    pub message: String,
    #[serde(default)]
    pub attachments: Vec<UploadedFile>,
}

/// Staff writing to a client first: the client gets the message by email and answers in their area.
pub async fn store(
    Authenticated(me): Authenticated<User>,
    Valid(form): Valid<OpenTicket>,
) -> laravel::Result<Redirect> {
    let client: Option<i64> = db::query!("SELECT id FROM users WHERE id = {form.client_id} AND role = 'client'")
        .scalar()
        .await?;
    let Some(user_id) = client else {
        invalid!(client_id => i18n::t("Choose a client."));
    };
    department_exists(form.department_id).await?;
    if let Err(message) = tickets::check_files(&form.attachments) {
        invalid!(attachments => message);
    }
    let (service_id, domain_id) = tickets::related_to(user_id, form.related).await?;

    let ticket = tickets::open(
        NewTicket {
            user_id,
            department_id: form.department_id,
            subject: form.subject.trim(),
            priority: &form.priority,
            service_id,
            domain_id,
        },
        Post {
            author: &me,
            body: form.message.trim(),
            files: &form.attachments,
            staff: true,
            internal: false,
        },
    )
    .await?;
    let me_id = me.id as i64;
    db::query!("UPDATE tickets SET assigned_to = {me_id} WHERE id = {ticket.id}")
        .update()
        .await?;
    inertia::flash(
        "success",
        i18n::t_with("Ticket :number sent to the client.", &[("number", &ticket.number)]),
    )?;

    Ok(Redirect::to(format!("/admin/tickets/{}", ticket.uuid)))
}

#[derive(Serialize, db::FromRow)]
pub struct ClientCard {
    pub uuid: Uuid,
    pub name: String,
    pub email: String,
    pub company: Option<String>,
}

#[derive(Serialize, db::FromRow)]
pub struct OtherTicket {
    pub uuid: Uuid,
    pub number: String,
    pub subject: String,
    pub status: String,
}

#[derive(Serialize, db::FromRow)]
pub struct CannedOption {
    pub uuid: Uuid,
    pub title: String,
    pub body: String,
}

pub async fn show(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::ticket(key).await?;
    let ticket = tickets::find(id).await?.or_abort(404)?;
    let messages = tickets::thread(id, true).await?;
    let related = tickets::related_of(&ticket).await?;
    let client = db::query!("SELECT uuid, name, email, company FROM users WHERE id = {ticket.user_id}")
        .select_one_as::<ClientCard>()
        .await?;
    let others = db::query!(
        "SELECT uuid, number, subject, status FROM tickets WHERE user_id = {ticket.user_id} AND id <> {id}
         ORDER BY last_reply_at DESC LIMIT 5"
    )
    .select_as::<OtherTicket>()
    .await?;
    let canned = db::query!("SELECT uuid, title, body FROM canned_replies ORDER BY title")
        .select_as::<CannedOption>()
        .await?;
    let departments = tickets::departments(true).await?;
    let staff = staff_options().await?;

    Ok(inertia::render(
        "Admin/Tickets/Show",
        props! {
            ticket, messages, related, client, others, canned, departments, staff,
            max_files => tickets::MAX_FILES, max_mb => tickets::MAX_FILE_MB,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct TicketDetails {
    pub department_id: i64,
    #[validate(required, one_of("low", "medium", "high", "urgent"))]
    pub priority: String,
    #[validate(
        required,
        one_of("open", "customer_reply", "answered", "in_progress", "on_hold", "closed")
    )]
    pub status: String,
    pub assigned_to: Option<i64>,
}

pub async fn update(
    Authenticated(me): Authenticated<User>,
    Params(key): Params<Uuid>,
    Valid(form): Valid<TicketDetails>,
) -> laravel::Result<Redirect> {
    let id = keys::ticket(key).await?;
    let ticket = tickets::find(id).await?.or_abort(404)?;
    department_exists(form.department_id).await?;
    if let Some(staff_id) = form.assigned_to {
        let active: Option<i64> =
            db::query!("SELECT id FROM users WHERE id = {staff_id} AND role = 'admin' AND status = 'active'")
                .scalar()
                .await?;
        if active.is_none() {
            invalid!(assigned_to => i18n::t("Choose an active member of staff."));
        }
    }

    db::query!(
        "UPDATE tickets SET department_id = {form.department_id}, priority = {form.priority},
            assigned_to = {form.assigned_to}, updated_at = now() WHERE id = {id}"
    )
    .update()
    .await?;
    if form.status != ticket.status {
        tickets::set_status(id, &form.status).await?;
    }
    if let Some(staff_id) = form.assigned_to
        && ticket.assigned_to != Some(staff_id)
    {
        let ticket = tickets::find(id).await?.or_abort(404)?;
        tickets::notify_assignee(&ticket, staff_id, &me).await?;
    }
    inertia::flash("success", i18n::t("Ticket updated."))?;

    Ok(Redirect::to(format!("/admin/tickets/{key}")))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StaffReply {
    #[validate(required, max_length(20000))]
    pub message: String,
    #[serde(default)]
    pub internal: bool,
    /// Where the ticket goes after the reply; answered unless staff choose otherwise.
    #[validate(one_of("answered", "in_progress", "on_hold", "closed"))]
    pub status: Option<String>,
    #[serde(default)]
    pub attachments: Vec<UploadedFile>,
}

/// An answer the client gets by email, or an internal note only staff see.
pub async fn reply(
    Authenticated(me): Authenticated<User>,
    Params(key): Params<Uuid>,
    Valid(form): Valid<StaffReply>,
) -> laravel::Result<Redirect> {
    let id = keys::ticket(key).await?;
    let ticket: Ticket = tickets::find(id).await?.or_abort(404)?;
    if let Err(message) = tickets::check_files(&form.attachments) {
        invalid!(attachments => message);
    }

    tickets::reply(
        &ticket,
        Post {
            author: &me,
            body: form.message.trim(),
            files: &form.attachments,
            staff: true,
            internal: form.internal,
        },
        form.status.as_deref(),
    )
    .await?;
    // Whoever answers an unassigned ticket takes it.
    if !form.internal && ticket.assigned_to.is_none() {
        let me_id = me.id as i64;
        db::query!("UPDATE tickets SET assigned_to = {me_id} WHERE id = {id}")
            .update()
            .await?;
    }
    inertia::flash(
        "success",
        if form.internal {
            i18n::t("Note added.")
        } else {
            i18n::t("Reply sent to the client.")
        },
    )?;

    Ok(Redirect::to(format!("/admin/tickets/{key}")))
}

pub async fn destroy(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::ticket(key).await?;
    tickets::delete(id).await?;
    inertia::flash("success", i18n::t("Ticket deleted."))?;

    Ok(Redirect::to("/admin/tickets"))
}

pub async fn attachment(Params((key, attachment)): Params<(Uuid, Uuid)>) -> laravel::Result<Response> {
    let id = keys::ticket(key).await?;

    tickets::download(id, attachment, true).await
}

/// Active staff, for assigning tickets.
pub async fn staff_options() -> laravel::Result<Vec<StaffOption>> {
    db::query!("SELECT id, name FROM users WHERE role = 'admin' AND status = 'active' ORDER BY name")
        .select_as()
        .await
}

async fn department_exists(id: i64) -> laravel::Result<()> {
    let found: Option<i64> = db::query!("SELECT id FROM ticket_departments WHERE id = {id}")
        .scalar()
        .await?;
    if found.is_none() {
        invalid!(department_id => i18n::t("Choose a department."));
    }

    Ok(())
}
