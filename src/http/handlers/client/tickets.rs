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
use crate::support::{i18n, keys, settings};

#[derive(Serialize, db::FromRow)]
pub struct TicketRow {
    pub uuid: Uuid,
    pub number: String,
    pub subject: String,
    pub department: String,
    pub status: String,
    pub priority: String,
    pub last_reply_at: Timestamp,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let user_id = user.id as i64;
    let tickets = db::query!(
        "SELECT t.uuid, t.number, t.subject, d.name AS department, t.status, t.priority, t.last_reply_at
         FROM tickets t JOIN ticket_departments d ON d.id = t.department_id
         WHERE t.user_id = {user_id}
         ORDER BY t.status = 'closed', t.last_reply_at DESC"
    )
    .select_as::<TicketRow>()
    .await?;

    Ok(inertia::render("Client/Tickets/Index", props! { tickets }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let departments = tickets::departments(false).await?;
    let related = tickets::related_options(user.id as i64).await?;
    let attachments = settings::support().await?.client_attachments;

    Ok(inertia::render(
        "Client/Tickets/Create",
        props! { departments, related, attachments, max_files => tickets::MAX_FILES, max_mb => tickets::MAX_FILE_MB },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct OpenTicket {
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

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<OpenTicket>,
) -> laravel::Result<Redirect> {
    let user_id = user.id as i64;
    let department: Option<i64> =
        db::query!("SELECT id FROM ticket_departments WHERE id = {form.department_id} AND visible")
            .scalar()
            .await?;
    let Some(department_id) = department else {
        invalid!(department_id => i18n::t("Choose a department."));
    };
    files_allowed(&form.attachments).await?;
    let (service_id, domain_id) = tickets::related_to(user_id, form.related).await?;

    let ticket = tickets::open(
        NewTicket {
            user_id,
            department_id,
            subject: form.subject.trim(),
            priority: &form.priority,
            service_id,
            domain_id,
        },
        Post {
            author: &user,
            body: form.message.trim(),
            files: &form.attachments,
            staff: false,
            internal: false,
        },
    )
    .await?;
    inertia::flash(
        "success",
        i18n::t_with(
            "Ticket :number opened. We'll reply soon.",
            &[("number", &ticket.number)],
        ),
    )?;

    Ok(Redirect::to(format!("/client/tickets/{}", ticket.uuid)))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let ticket = find(key, &user).await?;
    let messages = tickets::thread(ticket.id, false).await?;
    let related = tickets::related_of(&ticket).await?;
    let attachments = settings::support().await?.client_attachments;

    Ok(inertia::render(
        "Client/Tickets/Show",
        props! { ticket, messages, related, attachments, max_files => tickets::MAX_FILES, max_mb => tickets::MAX_FILE_MB },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Reply {
    #[validate(required, max_length(20000))]
    pub message: String,
    #[serde(default)]
    pub attachments: Vec<UploadedFile>,
}

/// A client's reply; replying to a closed ticket opens it again.
pub async fn reply(
    Authenticated(user): Authenticated<User>,
    Params(key): Params<Uuid>,
    Valid(form): Valid<Reply>,
) -> laravel::Result<Redirect> {
    let ticket = find(key, &user).await?;
    files_allowed(&form.attachments).await?;

    tickets::reply(
        &ticket,
        Post {
            author: &user,
            body: form.message.trim(),
            files: &form.attachments,
            staff: false,
            internal: false,
        },
        None,
    )
    .await?;
    inertia::flash("success", i18n::t("Reply sent."))?;

    Ok(Redirect::to(format!("/client/tickets/{key}")))
}

pub async fn close(Authenticated(user): Authenticated<User>, Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let ticket = find(key, &user).await?;
    tickets::set_status(ticket.id, "closed").await?;
    inertia::flash("success", i18n::t("Ticket closed. Reply any time to open it again."))?;

    Ok(Redirect::to(format!("/client/tickets/{key}")))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Rating {
    #[validate(min_value(1), max_value(5))]
    pub rating: i16,
}

/// How the client rates the help they got, once the ticket is closed.
pub async fn rate(
    Authenticated(user): Authenticated<User>,
    Params(key): Params<Uuid>,
    Valid(form): Valid<Rating>,
) -> laravel::Result<Redirect> {
    let ticket = find(key, &user).await?;
    laravel::abort_if(ticket.status != "closed", 404)?;
    db::query!("UPDATE tickets SET rating = {form.rating} WHERE id = {ticket.id}")
        .update()
        .await?;
    inertia::flash("success", i18n::t("Thanks for your feedback."))?;

    Ok(Redirect::to(format!("/client/tickets/{key}")))
}

pub async fn attachment(
    Authenticated(user): Authenticated<User>,
    Params((key, attachment)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Response> {
    let ticket = find(key, &user).await?;

    tickets::download(ticket.id, attachment, false).await
}

/// The client's own ticket, or a 404.
async fn find(key: Uuid, user: &User) -> laravel::Result<Ticket> {
    let id = keys::ticket(key).await?;
    let ticket = tickets::find(id).await?.or_abort(404)?;
    laravel::abort_if(ticket.user_id != user.id as i64, 404)?;

    Ok(ticket)
}

async fn files_allowed(files: &[UploadedFile]) -> laravel::Result<()> {
    if files.is_empty() {
        return Ok(());
    }
    if !settings::support().await?.client_attachments {
        invalid!(attachments => i18n::t("Attachments are switched off."));
    }
    if let Err(message) = tickets::check_files(files) {
        invalid!(attachments => message);
    }

    Ok(())
}
