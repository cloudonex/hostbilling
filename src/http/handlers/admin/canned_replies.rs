//! Answers staff use often, inserted into a reply and edited before sending.

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::support::{i18n, keys};

#[derive(Serialize, db::FromRow)]
pub struct CannedRow {
    pub uuid: Uuid,
    pub title: String,
    pub body: String,
    pub updated_at: Timestamp,
}

pub async fn index() -> laravel::Result<Page> {
    let replies = db::query!("SELECT uuid, title, body, updated_at FROM canned_replies ORDER BY title")
        .select_as::<CannedRow>()
        .await?;

    Ok(inertia::render("Admin/Support/CannedReplies", props! { replies }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CannedForm {
    #[validate(required, max_length(120))]
    pub title: String,
    #[validate(required, max_length(20000))]
    pub body: String,
}

pub async fn store(Valid(form): Valid<CannedForm>) -> laravel::Result<Redirect> {
    let title = form.title.trim();
    db::query!("INSERT INTO canned_replies (title, body) VALUES ({title}, {form.body})")
        .insert()
        .await?;
    inertia::flash("success", i18n::t("Canned reply added."))?;

    Ok(Redirect::to("/admin/canned-replies"))
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<CannedForm>) -> laravel::Result<Redirect> {
    let id = keys::canned_reply(key).await?;
    let title = form.title.trim();
    db::query!("UPDATE canned_replies SET title = {title}, body = {form.body}, updated_at = now() WHERE id = {id}")
        .update()
        .await?;
    inertia::flash("success", i18n::t("Canned reply saved."))?;

    Ok(Redirect::to("/admin/canned-replies"))
}

pub async fn destroy(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::canned_reply(key).await?;
    db::query!("DELETE FROM canned_replies WHERE id = {id}")
        .delete()
        .await?;
    inertia::flash("success", i18n::t("Canned reply deleted."))?;

    Ok(Redirect::to("/admin/canned-replies"))
}
