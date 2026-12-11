//! Invoices and quotes as PDF files, in the customer's language, for downloads and email attachments.

use laravel::db;
use laravel::http::client;
use laravel::mail::Attachment;
use laravel::storage;
use serde_json::{Value, json};

use crate::actions::invoices::{self, Invoice};
use crate::actions::quotes::{self, Quote};
use crate::mail::{self, money};
use crate::models::User;
use crate::support::{branding, countries, i18n, markdown, pdf, settings, tax};

const TEMPLATE: &str = include_str!("../../resources/pdf/document.typ");

/// Countries that print on US Letter paper rather than A4.
const LETTER_COUNTRIES: [&str; 8] = ["US", "CA", "MX", "PH", "CL", "CO", "VE", "PR"];

pub fn invoice_file_name(invoice: &Invoice) -> String {
    file_name("Invoice", &invoice.number)
}

pub fn quote_file_name(quote: &Quote) -> String {
    file_name("Quote", &quote.number)
}

/// The invoice in its client's language.
pub async fn invoice(invoice: &Invoice) -> laravel::Result<Vec<u8>> {
    let locale = i18n::for_user(invoice.user_id).await?;
    invoice_in(invoice, &locale).await
}

/// The quote in its client's language, or the website's for a lead.
pub async fn quote(quote: &Quote) -> laravel::Result<Vec<u8>> {
    let locale = match quote.user_id {
        Some(user_id) => i18n::for_user(user_id).await?,
        None => settings::get().await?.default_locale,
    };
    quote_in(quote, &locale).await
}

/// The PDF for an email. A PDF that can't be made is logged and left off, so the email still goes.
pub async fn invoice_attachment(invoice: &Invoice) -> Option<Attachment> {
    attachment(self::invoice(invoice).await, invoice_file_name(invoice))
}

pub async fn quote_attachment(quote: &Quote) -> Option<Attachment> {
    attachment(self::quote(quote).await, quote_file_name(quote))
}

pub async fn invoice_in(invoice: &Invoice, locale: &str) -> laravel::Result<Vec<u8>> {
    let client = User::find(invoice.user_id as u64)
        .await?
        .ok_or_else(|| laravel::Error::msg("invoice for a missing client"))?;
    let letterhead = Letterhead::load().await?;
    let items = invoices::items(invoice.id).await?;
    let payments: Vec<(String, Option<String>, i64, laravel::time::Timestamp)> = db::query!(
        "SELECT gateway, reference, amount, created_at FROM payments WHERE invoice_id = {invoice.id} ORDER BY id"
    )
    .select_as()
    .await?;
    let cash = |cents: i64| money(cents, &letterhead.symbol);

    let data = i18n::using(locale, || {
        let mut totals = totals(
            &letterhead.symbol,
            invoice.subtotal,
            invoice.discount,
            &invoice.taxes,
            invoice.tax_inclusive,
            invoice.total,
        );
        if invoice.amount_paid > 0 {
            totals.push(row(i18n::t("Paid"), cash(-invoice.amount_paid), "paid"));
            totals.push(row(i18n::t("Balance due"), cash(invoice.balance()), "total"));
        }
        let stamp = match invoice.status.as_str() {
            "paid" => Some(i18n::t("Paid")),
            "cancelled" => Some(i18n::t("Cancelled")),
            "refunded" => Some(i18n::t("Refunded")),
            _ => None,
        };
        let action = (invoice.status == "unpaid" && invoice.balance() > 0).then(|| {
            json!({
                "label": i18n::t("Pay online"),
                "url": mail::url(&format!("/client/invoices/{}", invoice.uuid)),
            })
        });

        letterhead.document(json!({
            "lang": locale,
            "title": i18n::t_with("Invoice :number", &[("number", &invoice.number)]),
            "heading": i18n::t("Invoice"),
            "number": invoice.number,
            "subject": Value::Null,
            "stamp": stamp,
            "company": letterhead.company(invoice.seller_tax_id.as_deref()),
            "client": json!({
                "label": i18n::t("Billed to"),
                "name": client.name,
                "lines": client_lines(&client, invoice.customer_tax_id.as_deref()),
            }),
            "dates": [
                { "label": i18n::t("Issued"), "value": invoice.issue_date.to_string() },
                { "label": i18n::t("Due"), "value": invoice.due_date.to_string() },
            ],
            "highlight": { "label": i18n::t("Balance due"), "value": cash(invoice.balance()) },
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
            "notes": text(invoice.notes.as_deref()),
            "terms": Value::Null,
            "action": action,
        }))
    });

    letterhead.render(data).await
}

pub async fn quote_in(quote: &Quote, locale: &str) -> laravel::Result<Vec<u8>> {
    let client = match quote.user_id {
        Some(user_id) => User::find(user_id as u64).await?,
        None => None,
    };
    let letterhead = Letterhead::load().await?;
    let items = quotes::items(quote.id).await?;
    let cash = |cents: i64| money(cents, &letterhead.symbol);

    let data = i18n::using(locale, || {
        let (name, lines) = match &client {
            Some(client) => (
                client.name.clone(),
                client_lines(client, quote.customer_tax_id.as_deref()),
            ),
            None => (
                quote.lead_name.clone().unwrap_or_default(),
                quote.lead_email.clone().into_iter().collect(),
            ),
        };
        let stamp = match quote.status.as_str() {
            "accepted" => Some(i18n::t("Accepted")),
            "declined" => Some(i18n::t("Declined")),
            "invoiced" => Some(i18n::t("Invoiced")),
            _ => None,
        };
        let action = (quote.status == "sent" && client.is_some()).then(|| {
            json!({
                "label": i18n::t("Review and accept"),
                "url": mail::url(&format!("/client/quotes/{}", quote.uuid)),
            })
        });

        letterhead.document(json!({
            "lang": locale,
            "title": i18n::t_with("Quote :number", &[("number", &quote.number)]),
            "heading": i18n::t("Quote"),
            "number": quote.number,
            "subject": quote.subject,
            "stamp": stamp,
            "company": letterhead.company(quote.seller_tax_id.as_deref()),
            "client": json!({ "label": i18n::t("Prepared for"), "name": name, "lines": lines }),
            "dates": [
                { "label": i18n::t("Issued"), "value": quote.created_at.to_string().chars().take(10).collect::<String>() },
                { "label": i18n::t("Valid until"), "value": quote.valid_until.to_string() },
            ],
            "highlight": { "label": i18n::t("Total"), "value": cash(quote.total) },
            "items": items.iter().map(|item| json!({
                "description": item.description,
                "period": Value::Null,
                "quantity": item.quantity.to_string(),
                "unit": cash(item.unit_amount),
                "amount": cash(item.amount),
            })).collect::<Vec<_>>(),
            "totals": totals(
                &letterhead.symbol,
                quote.subtotal,
                quote.discount,
                &quote.taxes,
                quote.tax_inclusive,
                quote.total,
            ),
            "payments": [],
            "tax_note": quote.tax_note.as_deref().map(i18n::t),
            "notes": text(quote.notes.as_deref()),
            "terms": text(quote.terms.as_deref()),
            "action": action,
        }))
    });

    letterhead.render(data).await
}

/// What every document shares: the company, its brand and the paper it prints on.
struct Letterhead {
    name: String,
    address: String,
    email: String,
    symbol: String,
    color: String,
    paper: &'static str,
    logo: Option<(&'static str, Vec<u8>)>,
}

impl Letterhead {
    async fn load() -> laravel::Result<Self> {
        let settings = settings::get().await?;
        let business = tax::settings().await?;
        let branding = branding::get().await?;

        Ok(Self {
            name: settings.company_name,
            address: settings.company_address,
            email: settings.company_email,
            symbol: settings.currency_symbol,
            color: branding::palette(&branding.primary_color)
                .and_then(|palette| palette.into_iter().find(|(shade, _)| *shade == 600).map(|(_, hex)| hex))
                .unwrap_or_else(|| branding::DEFAULT_COLOR.into()),
            paper: if LETTER_COUNTRIES.contains(&business.country.as_str()) {
                "us-letter"
            } else {
                "a4"
            },
            logo: logo(&branding.logo).await,
        })
    }

    fn company(&self, tax_id: Option<&str>) -> Value {
        json!({
            "name": self.name,
            "lines": lines([
                Some(self.address.clone()),
                Some(self.email.clone()),
                tax_id.map(|id| i18n::t_with("Tax number: :id", &[("id", &id)])),
            ]),
        })
    }

    /// The document's own data with the brand and the labels every document uses.
    fn document(&self, mut data: Value) -> Value {
        data["paper"] = json!(self.paper);
        data["color"] = json!(self.color);
        data["logo"] = json!(self.logo.as_ref().map(|(path, _)| *path));
        data["labels"] = json!({
            "description": i18n::t("Description"),
            "qty": i18n::t("Qty"),
            "unit": i18n::t("Unit"),
            "amount": i18n::t("Amount"),
            "transactions": i18n::t("Transactions"),
            "terms": i18n::t("Terms"),
        });
        data
    }

    async fn render(self, data: Value) -> laravel::Result<Vec<u8>> {
        let mut files = vec![("/data.json", serde_json::to_vec(&data)?)];
        files.extend(self.logo);

        pdf::render(TEMPLATE, files).await
    }
}

fn totals(symbol: &str, subtotal: i64, discount: i64, taxes: &Value, inclusive: bool, total: i64) -> Vec<Value> {
    let cash = |cents: i64| money(cents, symbol);
    let taxes: Vec<tax::Line> = serde_json::from_value(taxes.clone()).unwrap_or_default();
    let mut rows = vec![row(i18n::t("Subtotal"), cash(subtotal), "normal")];

    if discount > 0 {
        rows.push(row(i18n::t("Discount"), cash(-discount), "normal"));
    }
    if !inclusive {
        rows.extend(taxes.iter().map(|line| {
            row(
                format!("{} ({})", line.name, rate(line.rate)),
                cash(line.amount),
                "normal",
            )
        }));
    }
    rows.push(row(i18n::t("Total"), cash(total), "total"));
    if inclusive {
        rows.extend(taxes.iter().map(|line| {
            let label = i18n::t_with(
                "Includes :tax (:rate)",
                &[("tax", &line.name), ("rate", &rate(line.rate))],
            );
            row(label, cash(line.amount), "muted")
        }));
    }

    rows
}

fn client_lines(client: &User, tax_id: Option<&str>) -> Vec<String> {
    let place = [&client.city, &client.state, &client.postcode]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");

    lines([
        client.company.clone(),
        client.address1.clone(),
        client.address2.clone(),
        Some(place),
        client.country.as_deref().map(|code| countries::name(code).to_owned()),
        Some(client.email.clone()),
        tax_id.map(|id| i18n::t_with("Tax number: :id", &[("id", &id)])),
    ])
}

fn file_name(kind: &str, number: &str) -> String {
    let number: String = number
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' })
        .collect();

    format!("{kind}-{number}.pdf")
}

fn attachment(pdf: laravel::Result<Vec<u8>>, name: String) -> Option<Attachment> {
    match pdf {
        Ok(pdf) => Some(Attachment::from_bytes(pdf, name).content_type("application/pdf")),
        Err(error) => {
            tracing::warn!(%name, %error, "PDF left off the email");
            None
        }
    }
}

fn text(markdown: Option<&str>) -> Option<String> {
    markdown.map(markdown::to_text).filter(|text| !text.trim().is_empty())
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
