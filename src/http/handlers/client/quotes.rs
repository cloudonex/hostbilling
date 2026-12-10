use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::{activity, quotes};
use crate::models::User;
use crate::support::{i18n, keys};

#[derive(Serialize, db::FromRow)]
pub struct QuoteRow {
    pub id: i64,
    pub uuid: Uuid,
    pub number: String,
    pub subject: String,
    pub status: String,
    pub valid_until: Date,
    pub total: i64,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let user_id = user.id as i64;
    let quotes = db::query!(
        "SELECT id, uuid, number, subject, status, valid_until, total FROM quotes
         WHERE user_id = {user_id} AND status <> 'draft' ORDER BY id DESC"
    )
    .select_as::<QuoteRow>()
    .await?;

    Ok(inertia::render("Client/Quotes/Index", props! { quotes }))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::quote(key).await?;
    let quote = find(id, &user).await?;
    let items = quotes::items(id).await?;

    let notes = crate::support::markdown::to_html_option(quote.notes.as_deref());
    let terms = crate::support::markdown::to_html_option(quote.terms.as_deref());

    Ok(inertia::render(
        "Client/Quotes/Show",
        props! { quote, items, notes, terms },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Response {
    #[validate(required, one_of("accept", "decline"))]
    pub decision: String,
}

pub async fn respond(
    Authenticated(user): Authenticated<User>,
    Params(key): Params<Uuid>,
    Valid(input): Valid<Response>,
) -> laravel::Result<Redirect> {
    let id = keys::quote(key).await?;
    let quote = find(id, &user).await?;

    if quote.status != "sent" || quote.valid_until < laravel::time::today() {
        inertia::flash("error", i18n::t("This quote can no longer be changed."))?;
        return Ok(Redirect::to(format!("/client/quotes/{key}")));
    }

    if input.decision == "decline" {
        db::query!("UPDATE quotes SET status = 'declined', updated_at = now() WHERE id = {id}")
            .update()
            .await?;
        activity::log(
            quote.user_id,
            Some(user.id as i64),
            "quote.declined",
            &format!("Quote {} declined", quote.number),
        )
        .await?;

        return Ok(Redirect::to(format!("/client/quotes/{key}")));
    }

    db::query!("UPDATE quotes SET status = 'accepted', updated_at = now() WHERE id = {id}")
        .update()
        .await?;
    let invoice = quotes::convert(&quotes::find(id).await?.or_abort(404)?).await?;
    activity::log(
        quote.user_id,
        Some(user.id as i64),
        "quote.accepted",
        &format!("Quote {} accepted", quote.number),
    )
    .await?;
    inertia::flash("success", i18n::t("Quote accepted. Your invoice is ready."))?;

    let key = keys::invoice_key(invoice.id).await?;

    Ok(Redirect::to(format!("/client/invoices/{key}")))
}

async fn find(id: i64, user: &User) -> laravel::Result<quotes::Quote> {
    quotes::find(id)
        .await?
        .filter(|quote| quote.user_id == Some(user.id as i64) && quote.status != "draft")
        .or_abort(404)
}
