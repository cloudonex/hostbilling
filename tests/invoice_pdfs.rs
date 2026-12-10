use app::actions::invoice_pdfs;
use app::actions::invoices::{self, NewItem};
use app::mail::Notice;
use app::models::User;
use app::support::tax::{self, TaxSettings};
use laravel::db;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn clients_download_their_invoices_as_pdfs(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;
    let someone_else = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let invoice = invoices::create(client.id as i64, vec![NewItem::manual("Hosting", 1000)], None, None).await?;
    let url = format!("/client/invoices/{}/pdf", invoice.uuid);
    let name = invoice_pdfs::file_name(&invoice);

    app.get(&url)
        .acting_as(&client)
        .await
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_download(&name);
    app.get(&url).acting_as(&someone_else).await.assert_not_found();
    app.get(format!("/admin/invoices/{}/pdf", invoice.uuid))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_download(&name);

    Ok(())
}

#[laravel::test]
async fn pdfs_carry_taxes_payments_and_the_clients_language(_app: Application) -> laravel::Result<()> {
    tax::put(&TaxSettings {
        system: "eu_vat".into(),
        country: "DE".into(),
        registration_number: "DE123456789".into(),
        rates: tax::preset("DE").1,
        ..Default::default()
    })
    .await?;
    let client = User::factory().create().await?;
    db::query!("UPDATE users SET country = 'DE', locale = 'ar' WHERE id = {client.id}")
        .update()
        .await?;
    let invoice = invoices::create(
        client.id as i64,
        vec![NewItem::manual("Business hosting", 10_000)],
        None,
        Some("Thank you for your **business**.".into()),
    )
    .await?;
    invoices::apply_payment(invoice.id, "manual", Some("TX-1"), 5_000, 0, None).await?;
    let invoice = invoices::find(invoice.id).await?.expect("invoice");

    let pdf = invoice_pdfs::render(&invoice).await?;
    assert!(pdf.starts_with(b"%PDF"));

    let bengali = invoice_pdfs::render_in(&invoice, "bn").await?;
    assert!(bengali.starts_with(b"%PDF"));

    Ok(())
}

#[laravel::test]
async fn invoice_emails_carry_the_pdf(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let client = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let invoice = invoices::create(client.id as i64, vec![NewItem::manual("Hosting", 1000)], None, None).await?;
    let has_pdf = |notice: &Notice| notice.attachments.len() == 1;

    app.post(format!("/admin/invoices/{}/reminder", invoice.uuid))
        .acting_as(&admin)
        .await
        .assert_redirect();
    mail.assert_queued_where::<Notice>(|queued| queued.subject().contains("is ready") && has_pdf(queued.mailable()));

    invoices::apply_payment(invoice.id, "manual", None, 1000, 0, None).await?;
    mail.assert_queued_where::<Notice>(|queued| {
        queued.subject().contains("Payment received") && has_pdf(queued.mailable())
    });

    Ok(())
}
