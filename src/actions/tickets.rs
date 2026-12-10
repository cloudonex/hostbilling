//! Support tickets: a conversation between a client and the staff, with files and internal notes.

use laravel::db;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::storage;
use laravel::str::Uuid;
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;

use crate::actions::{activity, media};
use crate::mail::{self, Notice};
use crate::models::User;
use crate::support::{i18n, numbers, settings};

pub const STATUSES: &[&str] = &["open", "customer_reply", "answered", "in_progress", "on_hold", "closed"];
pub const PRIORITIES: &[&str] = &["low", "medium", "high", "urgent"];
/// Statuses where the client is waiting on the staff.
pub const AWAITING_STAFF: &[&str] = &["open", "customer_reply"];

pub const MAX_FILES: usize = 5;
pub const MAX_FILE_MB: u64 = 10;
/// A whole message with all its files, plus room for the text.
pub const MAX_UPLOAD_MB: usize = MAX_FILES * MAX_FILE_MB as usize + 1;
/// Screenshots, documents and archives, by the type their contents show; nothing a browser would run.
const EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "pdf", "zip", "doc", "docx", "xls", "xlsx",
];
/// Formats with no signature to check, accepted by name when the contents aren't some other known type.
const TEXT_EXTENSIONS: &[&str] = &["txt", "log", "csv"];

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Ticket {
    pub id: i64,
    pub uuid: Uuid,
    pub number: String,
    pub user_id: i64,
    pub department_id: i64,
    pub department: String,
    pub subject: String,
    pub status: String,
    pub priority: String,
    pub assigned_to: Option<i64>,
    pub service_id: Option<i64>,
    pub domain_id: Option<i64>,
    pub rating: Option<i16>,
    pub last_reply_at: Timestamp,
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

#[derive(Serialize, db::FromRow)]
pub struct MessageRow {
    pub id: i64,
    pub author_name: String,
    pub staff: bool,
    pub internal: bool,
    pub body: String,
    pub created_at: Timestamp,
}

#[derive(Serialize)]
pub struct Message {
    #[serde(flatten)]
    pub message: MessageRow,
    pub attachments: Vec<AttachmentRow>,
}

#[derive(Clone, Serialize, db::FromRow)]
pub struct AttachmentRow {
    pub uuid: Uuid,
    #[serde(skip)]
    pub message_id: i64,
    pub name: String,
    pub mime: Option<String>,
    pub size: i64,
}

/// What a new message says, and who wrote it.
pub struct Post<'a> {
    pub author: &'a User,
    pub body: &'a str,
    pub files: &'a [UploadedFile],
    /// Written from the admin panel. Staff browsing the client area still write as the client there.
    pub staff: bool,
    /// A staff note the client never sees.
    pub internal: bool,
}

pub async fn find(id: i64) -> laravel::Result<Option<Ticket>> {
    db::query!(
        "SELECT t.id, t.uuid, t.number, t.user_id, t.department_id, d.name AS department, t.subject, t.status,
            t.priority, t.assigned_to, t.service_id, t.domain_id, t.rating, t.last_reply_at, t.closed_at, t.created_at
         FROM tickets t JOIN ticket_departments d ON d.id = t.department_id WHERE t.id = {id}"
    )
    .select_one_as()
    .await
}

/// Checks files before anything is saved, so a refused file never leaves half a reply behind.
pub fn check_files(files: &[UploadedFile]) -> Result<(), String> {
    if files.len() > MAX_FILES {
        return Err(i18n::t_with("Attach at most :count files.", &[("count", &MAX_FILES)]));
    }
    for file in files {
        if file.size() == 0 {
            return Err(i18n::t("That file is empty."));
        }
        if file.size() > MAX_FILE_MB * 1024 * 1024 {
            return Err(i18n::t_with(
                "Files can be at most :limit MB.",
                &[("limit", &MAX_FILE_MB)],
            ));
        }
        // The type comes from the file's first bytes. Plain text has no signature, so it goes by its name.
        let allowed = match file.extension() {
            Some(extension) => EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()),
            None => file
                .client_extension()
                .is_some_and(|extension| TEXT_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())),
        };
        if !allowed {
            return Err(i18n::t(
                "Attach images, PDFs, text files, spreadsheets, Word documents or ZIP files.",
            ));
        }
    }

    Ok(())
}

pub struct NewTicket<'a> {
    pub user_id: i64,
    pub department_id: i64,
    pub subject: &'a str,
    pub priority: &'a str,
    pub service_id: Option<i64>,
    pub domain_id: Option<i64>,
}

/// Opens a ticket with its first message. Staff opening one for a client leave it answered, waiting on the client.
pub async fn open(ticket: NewTicket<'_>, post: Post<'_>) -> laravel::Result<Ticket> {
    let by_staff = post.staff;
    let status = if by_staff { "answered" } else { "open" };
    let placeholder = numbers::placeholder();
    let id: i64 = db::query!(
        "INSERT INTO tickets (number, user_id, department_id, subject, status, priority, service_id, domain_id)
         VALUES ({placeholder}, {ticket.user_id}, {ticket.department_id}, {ticket.subject}, {status},
            {ticket.priority}, {ticket.service_id}, {ticket.domain_id})
         RETURNING id"
    )
    .scalar()
    .await?
    .ok_or_else(|| laravel::Error::msg("ticket insert"))?;
    numbers::assign("tickets", id, "TKT-").await?;
    add_message(id, &post).await?;

    let ticket = find(id).await?.or_abort(404)?;
    activity::log(
        Some(ticket.user_id),
        Some(post.author.id as i64),
        "ticket.opened",
        &format!("Opened ticket {}: {}", ticket.number, ticket.subject),
    )
    .await?;

    if by_staff {
        notify_client(&ticket, post.body).await?;
    } else {
        notify_staff(&ticket, post.author, post.body, true).await?;
        acknowledge(&ticket).await?;
    }

    Ok(ticket)
}

/// Adds a reply or note and moves the ticket along: a client's reply waits on staff, a staff answer on the client.
pub async fn reply(ticket: &Ticket, post: Post<'_>, status: Option<&str>) -> laravel::Result<()> {
    add_message(ticket.id, &post).await?;
    let by_staff = post.staff;

    if post.internal {
        db::query!("UPDATE tickets SET updated_at = now() WHERE id = {ticket.id}")
            .update()
            .await?;
        return Ok(());
    }

    let status = match status {
        Some(status) => status,
        None if by_staff => "answered",
        None => "customer_reply",
    };
    db::query!(
        "UPDATE tickets SET status = {status}, last_reply_at = now(), updated_at = now(),
            closed_at = CASE WHEN {status} = 'closed' THEN now() ELSE NULL END
         WHERE id = {ticket.id}"
    )
    .update()
    .await?;

    if by_staff {
        notify_client(ticket, post.body).await
    } else {
        notify_staff(ticket, post.author, post.body, false).await
    }
}

pub async fn set_status(ticket_id: i64, status: &str) -> laravel::Result<()> {
    db::query!(
        "UPDATE tickets SET status = {status}, updated_at = now(),
            closed_at = CASE WHEN {status} = 'closed' THEN COALESCE(closed_at, now()) ELSE NULL END
         WHERE id = {ticket_id}"
    )
    .update()
    .await?;

    Ok(())
}

async fn add_message(ticket_id: i64, post: &Post<'_>) -> laravel::Result<()> {
    let author_id = post.author.id as i64;
    let staff = post.staff;
    let internal = staff && post.internal;
    let message_id: i64 = db::query!(
        "INSERT INTO ticket_messages (ticket_id, author_id, author_name, staff, internal, body)
         VALUES ({ticket_id}, {author_id}, {post.author.name}, {staff}, {internal}, {post.body})
         RETURNING id"
    )
    .scalar()
    .await?
    .ok_or_else(|| laravel::Error::msg("ticket message insert"))?;

    let disk = media::uploads().downloads_disk;
    let today = laravel::time::today();
    let directory = format!("tickets/{}/{:02}", today.year(), today.month());
    for file in post.files {
        let path = file.store(directory.clone()).disk(disk.as_str()).await?;
        let name = media::clean_name(file.client_name());
        let mime = file.content_type().or(file.client_content_type()).map(str::to_owned);
        let size = file.size() as i64;
        db::query!(
            "INSERT INTO ticket_attachments (message_id, disk, path, name, mime, size)
             VALUES ({message_id}, {disk}, {path}, {name}, {mime}, {size})"
        )
        .insert()
        .await?;
    }

    Ok(())
}

/// The conversation, oldest first. Clients never get internal notes.
pub async fn thread(ticket_id: i64, with_notes: bool) -> laravel::Result<Vec<Message>> {
    let messages: Vec<MessageRow> = db::query!(
        "SELECT id, author_name, staff, internal, body, created_at FROM ticket_messages
         WHERE ticket_id = {ticket_id} AND ({with_notes} OR NOT internal) ORDER BY id"
    )
    .select_as()
    .await?;
    let attachments: Vec<AttachmentRow> = db::query!(
        "SELECT a.uuid, a.message_id, a.name, a.mime, a.size FROM ticket_attachments a
         JOIN ticket_messages m ON m.id = a.message_id
         WHERE m.ticket_id = {ticket_id} AND ({with_notes} OR NOT m.internal) ORDER BY a.id"
    )
    .select_as()
    .await?;
    Ok(messages
        .into_iter()
        .map(|message| Message {
            attachments: attachments
                .iter()
                .filter(|attachment| attachment.message_id == message.id)
                .cloned()
                .collect(),
            message,
        })
        .collect())
}

/// Sends a file from a ticket, if it belongs to that ticket and the reader may see its message.
pub async fn download(ticket_id: i64, key: Uuid, with_notes: bool) -> laravel::Result<Response> {
    let row: Option<(String, String, String)> = db::query!(
        "SELECT a.disk, a.path, a.name FROM ticket_attachments a JOIN ticket_messages m ON m.id = a.message_id
         WHERE a.uuid = {key} AND m.ticket_id = {ticket_id} AND ({with_notes} OR NOT m.internal)"
    )
    .select_one_as()
    .await?;
    let (disk_name, path, name) = row.or_abort(404)?;
    let disk = storage::disk(&disk_name)?;

    if !matches!(disk_name.as_str(), "local" | "public")
        && let Ok(url) = disk.temporary_url(&path, 10.minutes()).await
    {
        return Ok(Redirect::to(url).into_response());
    }

    Ok(disk.download(&path)?.name(name).into_response())
}

/// Removes a ticket and its files.
pub async fn delete(ticket_id: i64) -> laravel::Result<()> {
    let files: Vec<(String, String)> = db::query!(
        "SELECT a.disk, a.path FROM ticket_attachments a JOIN ticket_messages m ON m.id = a.message_id
         WHERE m.ticket_id = {ticket_id}"
    )
    .select_as()
    .await?;
    db::query!("DELETE FROM tickets WHERE id = {ticket_id}")
        .delete()
        .await?;
    for (disk, path) in files {
        if let Err(error) = storage::disk(&disk)?.delete(&path).await {
            tracing::warn!(%error, path, "could not delete a ticket attachment");
        }
    }

    Ok(())
}

/// Closes tickets that staff answered and the client left alone for the configured number of days.
pub async fn close_inactive() -> laravel::Result<u64> {
    let days = settings::support().await?.auto_close_days;
    if days <= 0 {
        return Ok(0);
    }

    db::query!(
        "UPDATE tickets SET status = 'closed', closed_at = now(), updated_at = now()
         WHERE status = 'answered' AND last_reply_at < now() - make_interval(days => {days}::int)"
    )
    .update()
    .await
}

fn paragraphs(notice: Notice, body: &str) -> Notice {
    body.split("\n\n")
        .map(str::trim)
        .filter(|paragraph| !paragraph.is_empty())
        .fold(notice, |notice, paragraph| notice.line(paragraph))
}

/// Tells the client staff answered, quoting the answer.
async fn notify_client(ticket: &Ticket, body: &str) -> laravel::Result<()> {
    let email: Option<String> = db::query!("SELECT email FROM users WHERE id = {ticket.user_id}")
        .scalar()
        .await?;
    let Some(email) = email else { return Ok(()) };
    let locale = i18n::for_user(ticket.user_id).await?;
    let notice = i18n::using(&locale, || {
        let notice = Notice::new(i18n::t_with(
            "[:number] :subject",
            &[("number", &ticket.number), ("subject", &ticket.subject)],
        ))
        .line(i18n::t("Our team has replied to your support ticket."));
        paragraphs(notice, body)
            .detail(i18n::t("Ticket"), &ticket.number)
            .detail(i18n::t("Department"), &ticket.department)
            .action(
                i18n::t("View and reply"),
                mail::url(&format!("/client/tickets/{}", ticket.uuid)),
            )
    });

    notice.send_to(&email).await
}

/// Lets the client know their new ticket arrived.
async fn acknowledge(ticket: &Ticket) -> laravel::Result<()> {
    let email: Option<String> = db::query!("SELECT email FROM users WHERE id = {ticket.user_id}")
        .scalar()
        .await?;
    let Some(email) = email else { return Ok(()) };
    let locale = i18n::for_user(ticket.user_id).await?;
    let notice = i18n::using(&locale, || {
        Notice::new(i18n::t_with(
            "[:number] :subject",
            &[("number", &ticket.number), ("subject", &ticket.subject)],
        ))
        .line(i18n::t(
            "We've received your support ticket and will reply as soon as we can.",
        ))
        .detail(i18n::t("Ticket"), &ticket.number)
        .detail(i18n::t("Department"), &ticket.department)
        .action(
            i18n::t("View ticket"),
            mail::url(&format!("/client/tickets/{}", ticket.uuid)),
        )
    });

    notice.send_to(&email).await
}

/// Tells the staff a client wrote: the assignee if there is one, else the department's inbox.
async fn notify_staff(ticket: &Ticket, client: &User, body: &str, new: bool) -> laravel::Result<()> {
    let (email, locale) = match ticket.assigned_to {
        Some(staff_id) => {
            let email: Option<String> = db::query!("SELECT email FROM users WHERE id = {staff_id}")
                .scalar()
                .await?;
            (email, i18n::for_user(staff_id).await?)
        }
        None => {
            let department: Option<String> = db::query!(
                "SELECT email FROM ticket_departments WHERE id = {ticket.department_id} AND email IS NOT NULL"
            )
            .scalar()
            .await?;
            let email = department.or(Some(settings::get().await?.company_email));
            (email, i18n::for_staff().await?)
        }
    };
    let Some(email) = email.filter(|email| !email.is_empty()) else {
        return Ok(());
    };

    let notice = i18n::using(&locale, || {
        let subject = if new {
            i18n::t_with(
                "New ticket [:number] :subject",
                &[("number", &ticket.number), ("subject", &ticket.subject)],
            )
        } else {
            i18n::t_with(
                "Client reply [:number] :subject",
                &[("number", &ticket.number), ("subject", &ticket.subject)],
            )
        };
        let notice = Notice::new(subject).line(i18n::t_with(":name wrote:", &[("name", &client.name)]));
        paragraphs(notice, body)
            .detail(i18n::t("Department"), &ticket.department)
            .detail(i18n::t("Priority"), priority_label(&ticket.priority))
            .action(
                i18n::t("Open ticket"),
                mail::url(&format!("/admin/tickets/{}", ticket.uuid)),
            )
    });

    notice.send_to(&email).await
}

pub fn priority_label(priority: &str) -> String {
    match priority {
        "low" => i18n::t("Low"),
        "high" => i18n::t("High"),
        "urgent" => i18n::t("Urgent"),
        _ => i18n::t("Medium"),
    }
}

/// Tells a member of staff a ticket was handed to them.
pub async fn notify_assignee(ticket: &Ticket, staff_id: i64, by: &User) -> laravel::Result<()> {
    if staff_id == by.id as i64 {
        return Ok(());
    }
    let email: Option<String> = db::query!("SELECT email FROM users WHERE id = {staff_id} AND role = 'admin'")
        .scalar()
        .await?;
    let Some(email) = email else { return Ok(()) };
    let locale = i18n::for_user(staff_id).await?;
    let notice = i18n::using(&locale, || {
        Notice::new(i18n::t_with(
            "Assigned to you [:number] :subject",
            &[("number", &ticket.number), ("subject", &ticket.subject)],
        ))
        .line(i18n::t_with(
            ":name assigned this ticket to you.",
            &[("name", &by.name)],
        ))
        .detail(i18n::t("Department"), &ticket.department)
        .detail(i18n::t("Priority"), priority_label(&ticket.priority))
        .action(
            i18n::t("Open ticket"),
            mail::url(&format!("/admin/tickets/{}", ticket.uuid)),
        )
    });

    notice.send_to(&email).await
}

/// A service or domain a ticket can be about.
#[derive(Serialize, db::FromRow)]
pub struct Related {
    pub uuid: Uuid,
    pub kind: String,
    pub label: String,
}

/// The client's services and domains, for the "related to" choice.
pub async fn related_options(user_id: i64) -> laravel::Result<Vec<Related>> {
    db::query!(
        "SELECT s.uuid, 'service' AS kind, p.name || COALESCE(' - ' || s.domain, '') AS label
         FROM services s JOIN products p ON p.id = s.product_id
         WHERE s.user_id = {user_id} AND s.status NOT IN ('cancelled', 'terminated')
         UNION ALL
         SELECT uuid, 'domain', name FROM domains WHERE user_id = {user_id} AND status NOT IN ('cancelled', 'expired')
         ORDER BY kind DESC, label"
    )
    .select_as()
    .await
}

/// The service or domain a ticket is about, if any; only the client's own.
pub async fn related_to(user_id: i64, key: Option<Uuid>) -> laravel::Result<(Option<i64>, Option<i64>)> {
    let Some(key) = key else { return Ok((None, None)) };
    let service: Option<i64> = db::query!("SELECT id FROM services WHERE uuid = {key} AND user_id = {user_id}")
        .scalar()
        .await?;
    if service.is_some() {
        return Ok((service, None));
    }
    let domain: Option<i64> = db::query!("SELECT id FROM domains WHERE uuid = {key} AND user_id = {user_id}")
        .scalar()
        .await?;

    Ok((None, domain))
}

/// What the ticket is about, as shown beside it, with the item's key for a link.
pub async fn related_of(ticket: &Ticket) -> laravel::Result<Option<Related>> {
    if let Some(id) = ticket.service_id {
        return db::query!(
            "SELECT s.uuid, 'service' AS kind, p.name || COALESCE(' - ' || s.domain, '') AS label
             FROM services s JOIN products p ON p.id = s.product_id WHERE s.id = {id}"
        )
        .select_one_as()
        .await;
    }
    if let Some(id) = ticket.domain_id {
        return db::query!("SELECT uuid, 'domain' AS kind, name AS label FROM domains WHERE id = {id}")
            .select_one_as()
            .await;
    }

    Ok(None)
}

#[derive(Serialize, db::FromRow)]
pub struct DepartmentOption {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
}

/// Departments, in order; clients only get the visible ones.
pub async fn departments(all: bool) -> laravel::Result<Vec<DepartmentOption>> {
    db::query!("SELECT id, name, description FROM ticket_departments WHERE {all} OR visible ORDER BY sort, name")
        .select_as()
        .await
}
