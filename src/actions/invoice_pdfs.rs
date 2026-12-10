//! Invoices as PDF files, in the client's language, for downloads and email attachments.

use laravel::db;
use laravel::http::client;
use laravel::mail::Attachment;
use laravel::storage;
use serde_json::{Value, json};

use crate::actions::invoices::{self, Invoice};
use crate::mail::{self, money};
use crate::models::User;
use crate::support::{branding, countries, i18n, markdown, pdf, settings, tax};

const TEMPLATE: &str = include_str!("../../resources/pdf/invoice.typ");

/// Countries that print on US Letter paper rather than A4.
const LETTER_COUNTRIES: [&str; 8] = ["US", "CA", "MX", "PH", "CL", "CO", "VE", "PR"];

pub fn file_name(invoice: &Invoice) -> String {
    let number: String = invoice
        .number
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' })
        .collect();

    format!("Invoice-{number}.pdf")
}

/// The PDF for an email. A PDF that can't be made is logged and left off, so the email still goes.
pub async fn attachment(invoice: &Invoice) -> Option<Attachment> {
    match render(invoice).await {
        Ok(pdf) => Some(Attachment::from_bytes(pdf, file_name(invoice)).content_type("application/pdf")),
        Err(error) => {
            tracing::warn!(invoice = invoice.id, %error, "invoice PDF left off the email");
            None
        }
    }
}

/// The invoice in its client's language.
pub async fn render(invoice: &Invoice) -> laravel::Result<Vec<u8>> {
    let locale = i18n::for_user(invoice.user_id).await?;
    render_in(invoice, &locale).await
}

pub async fn render_in(invoice: &Invoice, locale: &str) -> laravel::Result<Vec<u8>> {
    let client = User::find(invoice.user_id as u64)
        .await?
        .ok_or_else(|| laravel::Error::msg("invoice for a missing client"))?;
    let settings = settings::get().await?;
    let business = tax::settings().await?;
    let branding = branding::get().await?;
    let items = invoices::items(invoice.id).await?;
    let payments: Vec<(String, Option<String>, i64, laravel::time::Timestamp)> = db::query!(
        "SELECT gateway, reference, amount, created_at FROM payments WHERE invoice_id = {invoice.id} ORDER BY id"
    )
    .select_as()
    .await?;

    let symbol = settings.currency_symbol.as_str();
    let cash = |cents: i64| money(cents, symbol);
    let logo = logo(&branding.logo).await;

    let data = i18n::using(locale, || {
        let taxes: Vec<tax::Line> = serde_json::from_value(invoice.taxes.clone()).unwrap_or_default();
        let tax_label = |line: &tax::Line| format!("{} ({})", line.name, rate(line.rate));
        let mut totals = vec![row(i18n::t("Subtotal"), cash(invoice.subtotal), "normal")];
        if invoice.discount > 0 {
            totals.push(row(i18n::t("Discount"), cash(-invoice.discount), "normal"));
        }
        if !invoice.tax_inclusive {
            totals.extend(
                taxes
                    .iter()
                    .map(|line| row(tax_label(line), cash(line.amount), "normal")),
            );
        }
        totals.push(row(i18n::t("Total"), cash(invoice.total), "total"));
        if invoice.tax_inclusive {
            totals.extend(taxes.iter().map(|line| {
                let label = i18n::t_with(
                    "Includes :tax (:rate)",
                    &[("tax", &line.name), ("rate", &rate(line.rate))],
                );
                row(label, cash(line.amount), "muted")
            }));
        }
        if invoice.amount_paid > 0 {
            totals.push(row(i18n::t("Paid"), cash(-invoice.amount_paid), "paid"));
            totals.push(row(i18n::t("Balance due"), cash(invoice.balance()), "total"));
        }

        let stamp = match invoice.status.as_str() {
            "paid" | "cancelled" | "refunded" => Some(i18n::t(&invoice.status)),
            _ => None,
        };
        let pay_url = (invoice.status == "unpaid" && invoice.balance() > 0)
            .then(|| mail::url(&format!("/client/invoices/{}", invoice.uuid)));

        json!({
            "lang": locale,
            "title": i18n::t_with("Invoice :number", &[("number", &invoice.number)]),
            "paper": if LETTER_COUNTRIES.contains(&business.country.as_str()) { "us-letter" } else { "a4" },
            "color": branding::palette(&branding.primary_color)
                .and_then(|palette| palette.into_iter().find(|(shade, _)| *shade == 600).map(|(_, hex)| hex))
                .unwrap_or_else(|| "#6420f5".into()),
            "logo": logo.as_ref().map(|(path, _)| *path),
            "labels": {
                "invoice": i18n::t("Invoice"),
                "billed_to": i18n::t("Billed to"),
                "issued": i18n::t("Issued"),
                "due": i18n::t("Due"),
                "balance_due": i18n::t("Balance due"),
                "description": i18n::t("Description"),
                "qty": i18n::t("Qty"),
                "unit": i18n::t("Unit"),
                "amount": i18n::t("Amount"),
                "transactions": i18n::t("Transactions"),
                "pay_online": i18n::t("Pay online"),
            },
            "number": invoice.number,
            "stamp": stamp,
            "issue_date": invoice.issue_date.to_string(),
            "due_date": invoice.due_date.to_string(),
            "balance": cash(invoice.balance()),
            "company": {
                "name": settings.company_name,
                "lines": lines([
                    Some(settings.company_address.clone()),
                    Some(settings.company_email.clone()),
                    invoice.seller_tax_id.as_ref().map(|id| i18n::t_with("Tax number: :id", &[("id", id)])),
                ]),
            },
            "client": {
                "name": client.name,
                "lines": lines([
                    client.company.clone(),
                    client.address1.clone(),
                    client.address2.clone(),
                    Some(
                        [&client.city, &client.state, &client.postcode]
                            .into_iter()
                            .flatten()
                            .filter(|part| !part.is_empty())
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(", "),
                    ),
                    client.country.as_deref().map(|code| countries::name(code).to_owned()),
                    Some(client.email.clone()),
                    invoice.customer_tax_id.as_ref().map(|id| i18n::t_with("Tax number: :id", &[("id", id)])),
                ]),
            },
            "items": items.iter().map(|item| json!({
                "description": item.description,
                "period": item.period_start.zip(item.period_end).map(|(start, end)| format!("{start} – {end}")),
                "quantity": item.quantity.to_string(),
                "unit": cash(item.unit_amount),
                "amount": cash(item.amount),
            })).collect::<Vec<_>>(),
            "totals": totals,
            "payments": payments.iter().map(|(gateway, reference, amount, at)| json!({
                "gateway": capitalize(gateway),
                "reference": reference.clone().unwrap_or_default(),
                "date": at.to_string().chars().take(10).collect::<String>(),
                "amount": cash(*amount),
            })).collect::<Vec<_>>(),
            "tax_note": invoice.tax_note.as_deref().map(i18n::t),
            "notes": invoice.notes.as_deref().map(markdown::to_text).filter(|notes| !notes.trim().is_empty()),
            "pay_url": pay_url,
        })
    });

    let mut files = vec![("/data.json", serde_json::to_vec(&data)?)];
    if let Some((path, bytes)) = logo {
        files.push((path, bytes));
    }

    pdf::render(TEMPLATE, files).await
}

fn row(label: String, amount: String, kind: &str) -> Value {
    json!({ "label": label, "amount": amount, "kind": kind })
}

fn lines<const N: usize>(parts: [Option<String>; N]) -> Vec<String> {
    parts
        .into_iter()
        .flatten()
        .flat_map(|part| part.lines().map(str::trim).map(str::to_owned).collect::<Vec<_>>())
        .filter(|line| !line.is_empty())
        .collect()
}

fn rate(thousandths: i64) -> String {
    let percent = format!("{:.3}", thousandths as f64 / 1000.0);
    format!("{}%", percent.trim_end_matches('0').trim_end_matches('.'))
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// The brand's logo, when it can be read; the PDF falls back to the company name.
async fn logo(value: &Option<String>) -> Option<(&'static str, Vec<u8>)> {
    let value = value.as_deref()?;
    let svg = value.split(['?', '#']).next()?.to_ascii_lowercase().ends_with(".svg");
    let path = if svg { "/logo.svg" } else { "/logo.img" };

    let bytes = if branding::is_legacy_path(value) {
        storage::disk("public").ok()?.get(value).await.ok()?.to_vec()
    } else {
        let url = if value.starts_with('/') {
            mail::url(value)
        } else {
            value.to_owned()
        };
        let response = client::get(&url)
            .timeout(std::time::Duration::from_secs(5))
            .await
            .ok()
            .filter(|response| response.successful())?;
        response.bytes().to_vec()
    };

    Some((path, bytes))
}
