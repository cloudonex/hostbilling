use app::actions::tickets;
use app::mail::Notice;
use app::models::User;
use app::support::settings::{self, Support};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::mail;
use laravel::storage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

async fn department(name: &str) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM ticket_departments WHERE name = {name}")
        .scalar()
        .await?;

    Ok(id.expect("seeded department"))
}

/// A client opens a ticket through the page and gets its key back.
async fn open(app: &Application, client: &User, subject: &str) -> laravel::Result<Uuid> {
    let technical = department("Technical support").await?;
    app.post("/client/tickets")
        .acting_as(client)
        .json(json!({
            "department_id": technical,
            "subject": subject,
            "priority": "high",
            "message": "My site shows a 500 error.\n\nIt started this morning.",
        }))
        .await
        .assert_redirect();
    let key: Option<Uuid> = db::query!("SELECT uuid FROM tickets WHERE subject = {subject}")
        .scalar()
        .await?;

    Ok(key.expect("ticket opened"))
}

async fn status(key: Uuid) -> laravel::Result<String> {
    let status: Option<String> = db::query!("SELECT status FROM tickets WHERE uuid = {key}")
        .scalar()
        .await?;

    Ok(status.expect("ticket"))
}

#[laravel::test]
async fn a_client_opens_a_ticket_and_the_staff_answer(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;

    let key = open(&app, &client, "Site is down").await?;
    assert_eq!(status(key).await?, "open");
    let number: Option<String> = db::query!("SELECT number FROM tickets WHERE uuid = {key}")
        .scalar()
        .await?;
    assert!(number.expect("number").starts_with("TKT-"));
    // The client gets a receipt; the staff inbox hears about the new ticket.
    mail.assert_queued_where::<Notice>(|queued| {
        queued.has_to(&client.email) && queued.mailable().subject.contains("Site is down")
    });
    mail.assert_queued_where::<Notice>(|queued| queued.mailable().subject.starts_with("New ticket"));

    app.get("/admin/tickets")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("tickets", 1)
        .equals("auth.tickets_awaiting", 1);

    app.post(format!("/admin/tickets/{key}/replies"))
        .acting_as(&admin)
        .json(json!({ "message": "We've restarted PHP. Could you check again?" }))
        .await
        .assert_redirect_to(format!("/admin/tickets/{key}"));
    assert_eq!(status(key).await?, "answered");
    app.assert_database_has("tickets", json!({ "uuid": key, "assigned_to": admin.id }))
        .await;
    mail.assert_queued_where::<Notice>(|queued| {
        queued.has_to(&client.email)
            && queued
                .mailable()
                .lines
                .iter()
                .any(|line| line.text.contains("restarted PHP"))
    });

    // The client's reply puts it back in the staff's queue.
    app.post(format!("/client/tickets/{key}/replies"))
        .acting_as(&client)
        .json(json!({ "message": "Working now, thanks!" }))
        .await
        .assert_redirect_to(format!("/client/tickets/{key}"));
    assert_eq!(status(key).await?, "customer_reply");

    Ok(())
}

#[laravel::test]
async fn internal_notes_never_reach_the_client(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    storage::fake("local")?;
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;
    let key = open(&app, &client, "Billing question").await?;

    app.post(format!("/admin/tickets/{key}/replies"))
        .acting_as(&admin)
        .form([("message", "Client is on the legacy plan."), ("internal", "true")])
        .attach(
            "attachments[]",
            Attachment::from_data(b"debug output".to_vec(), "notes.txt"),
        )
        .await
        .assert_redirect_to(format!("/admin/tickets/{key}"));
    // A note leaves the ticket waiting and emails nobody.
    assert_eq!(status(key).await?, "open");
    assert!(!mail.queued::<Notice>().iter().any(|queued| {
        queued
            .mailable()
            .lines
            .iter()
            .any(|line| line.text.contains("legacy plan"))
    }));

    app.get(format!("/client/tickets/{key}"))
        .acting_as(&client)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("messages", 1);
    let note_file: Option<Uuid> = db::query!("SELECT uuid FROM ticket_attachments WHERE name = 'notes.txt'")
        .scalar()
        .await?;
    let note_file = note_file.expect("note attachment");
    app.get(format!("/client/tickets/{key}/attachments/{note_file}"))
        .acting_as(&client)
        .await
        .assert_not_found();
    app.get(format!("/admin/tickets/{key}/attachments/{note_file}"))
        .acting_as(&admin)
        .await
        .assert_download("notes.txt");

    Ok(())
}

#[laravel::test]
async fn clients_attach_files_and_only_see_their_own_tickets(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let disk = storage::fake("local")?;
    let client = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let key = open(&app, &client, "Screenshot attached").await?;

    app.post(format!("/client/tickets/{key}/replies"))
        .acting_as(&client)
        .form([("message", "Here is the error.")])
        .attach("attachments[]", Attachment::fake_image("error.png", 32, 32))
        .await
        .assert_redirect();
    let (file, path): (Uuid, String) = db::query!("SELECT uuid, path FROM ticket_attachments WHERE name = 'error.png'")
        .select_one_as()
        .await?
        .expect("attachment stored");
    disk.assert_exists(&path).await;
    app.get(format!("/client/tickets/{key}/attachments/{file}"))
        .acting_as(&client)
        .await
        .assert_download("error.png");

    app.post(format!("/client/tickets/{key}/replies"))
        .acting_as(&client)
        .from(&format!("/client/tickets/{key}"))
        .form([("message", "And this.")])
        .attach("attachments[]", Attachment::from_data(b"MZ".to_vec(), "tool.exe"))
        .await
        .assert_invalid(&["attachments"]);

    settings::put_support(&Support {
        auto_close_days: 7,
        client_attachments: false,
    })
    .await?;
    app.post(format!("/client/tickets/{key}/replies"))
        .acting_as(&client)
        .from(&format!("/client/tickets/{key}"))
        .form([("message", "One more.")])
        .attach("attachments[]", Attachment::fake_image("more.png", 8, 8))
        .await
        .assert_invalid(&["attachments"]);

    for path in [
        format!("/client/tickets/{key}"),
        format!("/client/tickets/{key}/attachments/{file}"),
    ] {
        app.get(path).acting_as(&stranger).await.assert_not_found();
    }
    app.post(format!("/client/tickets/{key}/replies"))
        .acting_as(&stranger)
        .json(json!({ "message": "Not mine" }))
        .await
        .assert_not_found();
    app.get("/client/tickets")
        .acting_as(&stranger)
        .await
        .assert_inertia()
        .has_count("tickets", 0);

    Ok(())
}

#[laravel::test]
async fn closing_reopening_and_rating(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let client = User::factory().create().await?;
    let key = open(&app, &client, "Quick question").await?;

    app.post(format!("/client/tickets/{key}/rating"))
        .acting_as(&client)
        .json(json!({ "rating": 5 }))
        .await
        .assert_not_found();
    app.post(format!("/client/tickets/{key}/closure"))
        .acting_as(&client)
        .await
        .assert_redirect();
    assert_eq!(status(key).await?, "closed");
    app.post(format!("/client/tickets/{key}/rating"))
        .acting_as(&client)
        .json(json!({ "rating": 4 }))
        .await
        .assert_redirect();
    app.assert_database_has("tickets", json!({ "uuid": key, "rating": 4 }))
        .await;

    app.post(format!("/client/tickets/{key}/replies"))
        .acting_as(&client)
        .json(json!({ "message": "Actually, one more thing." }))
        .await
        .assert_redirect();
    assert_eq!(status(key).await?, "customer_reply");

    Ok(())
}

#[laravel::test]
async fn answered_tickets_close_when_the_client_goes_quiet(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let client = User::factory().create().await?;
    let quiet = open(&app, &client, "Quiet").await?;
    let recent = open(&app, &client, "Recent").await?;
    let waiting = open(&app, &client, "Waiting on us").await?;
    db::query!(
        "UPDATE tickets SET status = 'answered', last_reply_at = now() - interval '8 days' WHERE uuid = {quiet}"
    )
    .update()
    .await?;
    db::query!(
        "UPDATE tickets SET status = 'answered', last_reply_at = now() - interval '2 days' WHERE uuid = {recent}"
    )
    .update()
    .await?;
    db::query!("UPDATE tickets SET last_reply_at = now() - interval '30 days' WHERE uuid = {waiting}")
        .update()
        .await?;

    assert_eq!(tickets::close_inactive().await?, 1);
    assert_eq!(status(quiet).await?, "closed");
    assert_eq!(status(recent).await?, "answered");
    assert_eq!(status(waiting).await?, "open");

    settings::put_support(&Support {
        auto_close_days: 0,
        client_attachments: true,
    })
    .await?;
    db::query!("UPDATE tickets SET last_reply_at = now() - interval '90 days' WHERE uuid = {recent}")
        .update()
        .await?;
    assert_eq!(tickets::close_inactive().await?, 0);

    Ok(())
}

#[laravel::test]
async fn roles_decide_who_reads_answers_and_sets_up_support(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let readers: Option<i64> =
        db::query!("INSERT INTO roles (name, permissions) VALUES ('Readers', '[\"tickets.view\"]') RETURNING id")
            .scalar()
            .await?;
    let reader = User::factory().staff(readers.expect("role")).create().await?;
    let support: Option<i64> = db::query!("SELECT id FROM roles WHERE name = 'Support'")
        .scalar()
        .await?;
    let agent = User::factory().staff(support.expect("role")).create().await?;
    let client = User::factory().create().await?;
    let key = open(&app, &client, "Who can help?").await?;

    app.get(format!("/admin/tickets/{key}"))
        .acting_as(&reader)
        .await
        .assert_ok();
    app.post(format!("/admin/tickets/{key}/replies"))
        .acting_as(&reader)
        .json(json!({ "message": "Hi" }))
        .await
        .assert_forbidden();
    app.post(format!("/admin/tickets/{key}/replies"))
        .acting_as(&agent)
        .json(json!({ "message": "Hi, looking now." }))
        .await
        .assert_redirect();
    // Setting up departments and canned replies is a separate permission.
    app.get("/admin/ticket-departments")
        .acting_as(&agent)
        .await
        .assert_forbidden();
    app.post("/admin/canned-replies")
        .acting_as(&agent)
        .json(json!({ "title": "Hello", "body": "Hi {client}" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn assigning_a_ticket_tells_the_assignee(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let colleague = User::factory().admin().create().await?;
    let client = User::factory().create().await?;
    let key = open(&app, &client, "Hand me over").await?;
    let billing = department("Billing").await?;

    app.put(format!("/admin/tickets/{key}"))
        .acting_as(&admin)
        .json(json!({ "department_id": billing, "priority": "urgent", "status": "in_progress", "assigned_to": colleague.id }))
        .await
        .assert_redirect_to(format!("/admin/tickets/{key}"));
    app.assert_database_has(
        "tickets",
        json!({ "uuid": key, "department_id": billing, "priority": "urgent", "status": "in_progress", "assigned_to": colleague.id }),
    )
    .await;
    mail.assert_queued_where::<Notice>(|queued| {
        queued.has_to(&colleague.email) && queued.mailable().subject.starts_with("Assigned to you")
    });

    // A client can't be given a ticket to work on.
    app.put(format!("/admin/tickets/{key}"))
        .acting_as(&admin)
        .from(&format!("/admin/tickets/{key}"))
        .json(json!({ "department_id": billing, "priority": "urgent", "status": "in_progress", "assigned_to": client.id }))
        .await
        .assert_invalid(&["assigned_to"]);

    Ok(())
}

#[laravel::test]
async fn departments_in_use_stay_and_hidden_ones_are_staff_only(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;
    let key = open(&app, &client, "In use").await?;
    let technical: Option<Uuid> = db::query!("SELECT uuid FROM ticket_departments WHERE name = 'Technical support'")
        .scalar()
        .await?;

    app.delete(format!("/admin/ticket-departments/{}", technical.expect("department")))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.assert_database_has("ticket_departments", json!({ "name": "Technical support" }))
        .await;

    let sales = department("Sales").await?;
    db::query!("UPDATE ticket_departments SET visible = FALSE WHERE id = {sales}")
        .update()
        .await?;
    app.post("/client/tickets")
        .acting_as(&client)
        .from("/client/tickets/create")
        .json(json!({ "department_id": sales, "subject": "Hidden", "priority": "low", "message": "Hello" }))
        .await
        .assert_invalid(&["department_id"]);
    assert!(!key.is_nil());

    Ok(())
}
