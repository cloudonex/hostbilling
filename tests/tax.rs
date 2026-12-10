use app::actions::invoices::{self, Invoice, NewItem};
use app::models::User;
use app::support::tax::{self, TaxSettings};
use laravel::db;
use laravel::http::client;
use laravel::testing::prelude::*;

async fn use_tax(
    system: &str,
    country: &str,
    state: &str,
    change: impl FnOnce(&mut TaxSettings),
) -> laravel::Result<()> {
    let mut settings = TaxSettings {
        system: system.into(),
        country: country.into(),
        state: state.into(),
        rates: tax::preset(country).1,
        ..Default::default()
    };
    change(&mut settings);
    tax::put(&settings).await
}

async fn client_in(country: &str, state: &str, tax_id: Option<&str>) -> laravel::Result<User> {
    let client = User::factory().create().await?;
    let status = if tax_id.is_some() { "valid" } else { "" };
    db::query!(
        "UPDATE users SET country = {country}, state = {state}, tax_id = {tax_id}, tax_id_status = {status}
         WHERE id = {client.id}"
    )
    .update()
    .await?;

    Ok(User::find(client.id).await?.expect("client"))
}

async fn invoice_for(client: &User, amount: i64) -> laravel::Result<Invoice> {
    invoices::create(client.id as i64, vec![NewItem::manual("Hosting", amount)], None, None).await
}

fn names(invoice: &Invoice) -> Vec<(String, i64, i64)> {
    invoice
        .taxes
        .as_array()
        .expect("taxes")
        .iter()
        .map(|line| {
            (
                line["name"].as_str().unwrap_or_default().to_owned(),
                line["rate"].as_i64().unwrap_or_default(),
                line["amount"].as_i64().unwrap_or_default(),
            )
        })
        .collect()
}

#[laravel::test]
async fn eu_vat_follows_where_the_customer_is(_app: Application) -> laravel::Result<()> {
    use_tax("eu_vat", "DE", "", |settings| {
        settings.eu_oss = true;
        settings.registration_number = "DE123456789".into();
    })
    .await?;

    let local = invoice_for(&client_in("DE", "", None).await?, 10_000).await?;
    assert_eq!(names(&local), [("VAT".into(), 19_000, 1_900)]);
    assert_eq!(local.total, 11_900);
    assert_eq!(local.seller_tax_id.as_deref(), Some("DE123456789"));

    let french_consumer = invoice_for(&client_in("FR", "", None).await?, 10_000).await?;
    assert_eq!(names(&french_consumer), [("VAT".into(), 20_000, 2_000)]);

    let french_business = invoice_for(&client_in("FR", "", Some("FR40303265045")).await?, 10_000).await?;
    assert!(names(&french_business).is_empty());
    assert_eq!(french_business.total, 10_000);
    assert!(
        french_business
            .tax_note
            .as_deref()
            .unwrap_or_default()
            .starts_with("Reverse charge")
    );
    assert_eq!(french_business.customer_tax_id.as_deref(), Some("FR40303265045"));

    let american = invoice_for(&client_in("US", "NY", None).await?, 10_000).await?;
    assert!(names(&american).is_empty());
    assert_eq!(
        american.tax_note.as_deref(),
        Some("VAT not charged: the customer is outside the EU.")
    );

    Ok(())
}

#[laravel::test]
async fn without_oss_eu_consumers_pay_the_home_rate(_app: Application) -> laravel::Result<()> {
    use_tax("eu_vat", "DE", "", |_| {}).await?;

    let invoice = invoice_for(&client_in("FR", "", None).await?, 10_000).await?;
    assert_eq!(names(&invoice), [("VAT".into(), 19_000, 1_900)]);

    Ok(())
}

#[laravel::test]
async fn quebec_pays_gst_and_qst(_app: Application) -> laravel::Result<()> {
    use_tax("rates", "CA", "ON", |_| {}).await?;

    let quebec = invoice_for(&client_in("CA", "QC", None).await?, 10_000).await?;
    assert_eq!(names(&quebec), [("GST".into(), 5_000, 500), ("QST".into(), 9_975, 998)]);
    assert_eq!(quebec.total, 11_498);

    let ontario = invoice_for(&client_in("CA", "ON", None).await?, 10_000).await?;
    assert_eq!(names(&ontario), [("HST".into(), 13_000, 1_300)]);

    let abroad = invoice_for(&client_in("GB", "", None).await?, 10_000).await?;
    assert!(names(&abroad).is_empty());

    Ok(())
}

#[laravel::test]
async fn india_splits_gst_within_the_state(_app: Application) -> laravel::Result<()> {
    use_tax("india_gst", "IN", "MH", |_| {}).await?;

    let same_state = invoice_for(&client_in("IN", "MH", None).await?, 10_000).await?;
    assert_eq!(
        names(&same_state),
        [("CGST".into(), 9_000, 900), ("SGST".into(), 9_000, 900)]
    );

    let other_state = invoice_for(&client_in("IN", "KA", None).await?, 10_000).await?;
    assert_eq!(names(&other_state), [("IGST".into(), 18_000, 1_800)]);

    let export = invoice_for(&client_in("US", "CA", None).await?, 10_000).await?;
    assert!(names(&export).is_empty());
    assert!(
        export
            .tax_note
            .as_deref()
            .unwrap_or_default()
            .contains("export under LUT")
    );

    Ok(())
}

#[laravel::test]
async fn prices_can_include_tax(_app: Application) -> laravel::Result<()> {
    use_tax("rates", "GB", "", |settings| settings.prices_include_tax = true).await?;

    let invoice = invoice_for(&client_in("GB", "", None).await?, 12_000).await?;
    assert_eq!(names(&invoice), [("VAT".into(), 20_000, 2_000)]);
    assert!(invoice.tax_inclusive);
    assert_eq!(invoice.total, 12_000);

    Ok(())
}

#[laravel::test]
async fn exempt_clients_and_added_funds_are_never_taxed(_app: Application) -> laravel::Result<()> {
    use_tax("rates", "GB", "", |_| {}).await?;
    let client = client_in("GB", "", None).await?;

    let funds = invoices::create(
        client.id as i64,
        vec![NewItem::manual("Add funds", 5_000).untaxed()],
        None,
        None,
    )
    .await?;
    assert_eq!(funds.tax, 0);
    assert_eq!(funds.total, 5_000);

    db::query!("UPDATE users SET tax_exempt = TRUE WHERE id = {client.id}")
        .update()
        .await?;
    let exempt = invoice_for(&client, 10_000).await?;
    assert_eq!(exempt.tax, 0);
    assert_eq!(exempt.tax_note.as_deref(), Some("Tax exempt customer."));

    Ok(())
}

#[laravel::test]
async fn invoices_keep_their_taxes_when_settings_change(_app: Application) -> laravel::Result<()> {
    use_tax("rates", "GB", "", |_| {}).await?;
    let client = client_in("GB", "", None).await?;
    let invoice = invoice_for(&client, 10_000).await?;

    use_tax("none", "GB", "", |_| {}).await?;
    invoices::add_item(invoice.id, &NewItem::manual("Extra", 5_000), 1).await?;
    invoices::recalculate(invoice.id).await?;

    let invoice = invoices::find(invoice.id).await?.expect("invoice");
    assert_eq!(names(&invoice), [("VAT".into(), 20_000, 3_000)]);
    assert_eq!(invoice.total, 18_000);

    Ok(())
}

#[laravel::test]
async fn only_admins_change_tax_settings(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;

    app.get("/admin/settings/tax")
        .acting_as(&client)
        .await
        .assert_not_found();
    app.get("/admin/settings/tax").acting_as(&admin).await.assert_ok();

    app.put("/admin/settings/tax")
        .acting_as(&admin)
        .json(json!({ "system": "eu_vat", "country": "US", "rates": [] }))
        .await
        .assert_invalid(&["country"]);

    app.put("/admin/settings/tax")
        .acting_as(&admin)
        .json(json!({
            "system": "rates", "country": "ca", "state": "on", "registration_number": " 123456789RT0001 ",
            "rates": [
                { "country": "ca", "state": "qc", "name": "GST", "rate": 5000 },
                { "country": "ca", "state": "qc", "name": "QST", "rate": 9975 },
            ],
        }))
        .await
        .assert_redirect();

    let saved = tax::settings().await?;
    assert_eq!((saved.country.as_str(), saved.state.as_str()), ("CA", "ON"));
    assert_eq!(saved.registration_number, "123456789RT0001");
    assert_eq!(saved.rates[1].state, "QC");
    assert_eq!(saved.rates[1].rate, 9_975);

    Ok(())
}

#[laravel::test]
async fn vat_numbers_are_checked_with_vies(app: Application) -> laravel::Result<()> {
    use_tax("eu_vat", "DE", "", |settings| settings.vies_check = true).await?;
    let client = client_in("FR", "", None).await?;
    let profile = |tax_id: &str| json!({ "name": "Marie", "country": "FR", "tax_id": tax_id });

    app.put("/client/account")
        .acting_as(&client)
        .json(profile("DE811569869"))
        .await
        .assert_invalid(&["tax_id"]);

    let _vies = client::fake().with("ec.europa.eu/*", json!({ "isValid": false, "userError": "INVALID" }));
    app.put("/client/account")
        .acting_as(&client)
        .json(profile("FR40303265045"))
        .await
        .assert_invalid(&["tax_id"]);
    drop(_vies);

    let _vies = client::fake().with("ec.europa.eu/*", json!({ "isValid": true, "userError": "VALID" }));
    app.put("/client/account")
        .acting_as(&client)
        .json(profile("40303265045"))
        .await
        .assert_redirect();

    let client = User::find(client.id).await?.expect("client");
    assert_eq!(client.tax_id.as_deref(), Some("FR40303265045"));
    assert_eq!(client.tax_id_status, "valid");

    Ok(())
}

#[laravel::test]
async fn gstins_must_be_well_formed(app: Application) -> laravel::Result<()> {
    use_tax("india_gst", "IN", "MH", |_| {}).await?;
    let client = client_in("IN", "KA", None).await?;
    let profile = |tax_id: &str| json!({ "name": "Asha", "country": "IN", "state": "KA", "tax_id": tax_id });

    app.put("/client/account")
        .acting_as(&client)
        .json(profile("12345"))
        .await
        .assert_invalid(&["tax_id"]);
    app.put("/client/account")
        .acting_as(&client)
        .json(profile("29AAPFU0939F1ZV"))
        .await
        .assert_redirect();

    Ok(())
}
