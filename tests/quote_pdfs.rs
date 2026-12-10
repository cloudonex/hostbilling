use app::actions::pdfs;
use app::actions::quotes::{self, Quote};
use app::mail::Notice;
use app::models::User;
use laravel::db;
use laravel::mail;
use laravel::testing::prelude::*;

async fn quote_from(app: &Application, admin: &User, recipient: serde_json::Value) -> laravel::Result<Quote> {
    let mut form = json!({
        "subject": "New website", "valid_until": "2030-01-01",
        "notes": "Includes **two** rounds of changes.", "terms": "50% up front.",
        "items": [{ "description": "Design", "quantity": 2, "unit_amount": 25_000 }],
    });
    form.as_object_mut()
        .expect("a form")
        .extend(recipient.as_object().expect("a recipient").clone());
    app.post("/admin/quotes")
        .acting_as(admin)
        .json(form)
        .await
        .assert_redirect();

    let id: Option<i64> = db::query!("SELECT id FROM quotes ORDER BY id DESC LIMIT 1")
        .scalar()
        .await?;
    Ok(quotes::find(id.expect("a quote")).await?.expect("a quote"))
}

#[laravel::test]
async fn clients_download_quotes_sent_to_them(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;
    let someone_else = User::factory().create().await?;
    let quote = quote_from(&app, &admin, json!({ "user_id": client.id })).await?;
    let url = format!("/client/quotes/{}/pdf", quote.uuid);
    let name = pdfs::quote_file_name(&quote);

    app.get(&url).acting_as(&client).await.assert_not_found();
    app.get(format!("/admin/quotes/{}/pdf", quote.uuid))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_download(&name);

    db::query!("UPDATE quotes SET status = 'sent' WHERE id = {quote.id}")
        .update()
        .await?;
    app.get(&url)
        .acting_as(&client)
        .await
        .assert_ok()
        .assert_download(&name);
    app.get(&url).acting_as(&someone_else).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn emailed_quotes_carry_the_pdf_also_for_leads(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let quote = quote_from(
        &app,
        &admin,
        json!({ "lead_name": "Ada Lovelace", "lead_email": "ada@example.test" }),
    )
    .await?;

    assert!(pdfs::quote(&quote).await?.starts_with(b"%PDF"));
    assert!(pdfs::quote_in(&quote, "ar").await?.starts_with(b"%PDF"));

    app.post(format!("/admin/quotes/{}/delivery", quote.uuid))
        .acting_as(&admin)
        .await
        .assert_redirect();
    mail.assert_queued_where::<Notice>(|queued| queued.mailable().attachments.len() == 1);

    Ok(())
}
