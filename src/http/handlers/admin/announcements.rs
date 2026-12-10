use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use super::catalog::slugify;
use crate::support::content;
use crate::support::i18n;

#[derive(Serialize, db::FromRow)]
struct AnnouncementRow {
    id: i64,
    slug: String,
    title: String,
    body: String,
    published: bool,
    published_at: Timestamp,
    #[db(json)]
    translations: serde_json::Value,
}

pub async fn index() -> laravel::Result<Page> {
    let announcements = db::query!(
        "SELECT id, slug, title, body, published, published_at, translations FROM announcements ORDER BY published_at DESC"
    )
    .select_as::<AnnouncementRow>()
    .await?;

    let content_languages = content::language_options().await?;

    Ok(inertia::render(
        "Admin/Announcements",
        props! { announcements, content_languages },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct AnnouncementForm {
    #[validate(required, max_length(255))]
    pub title: String,
    /// Markdown.
    #[serde(default)]
    #[validate(max_length(100000))]
    pub body: String,
    pub published: bool,
    /// Other languages' title and body.
    #[serde(default)]
    pub translations: serde_json::Value,
}

pub async fn store(Valid(form): Valid<AnnouncementForm>) -> laravel::Result<Redirect> {
    let slug = format!("{}-{}", slugify(&form.title), laravel::str::random(4).to_lowercase());
    let body = form.body.trim();
    let translations = content::clean(&form.translations, &serde_json::Value::Null, content::ANNOUNCEMENT)?;

    db::query!(
        "INSERT INTO announcements (title, slug, body, published, translations)
         VALUES ({form.title}, {slug}, {body}, {form.published}, {translations})"
    )
    .insert()
    .await?;
    inertia::flash("success", i18n::t("Announcement published."))?;

    Ok(Redirect::to("/admin/announcements"))
}

pub async fn update(Params(id): Params<i64>, Valid(form): Valid<AnnouncementForm>) -> laravel::Result<Redirect> {
    let body = form.body.trim();
    let saved = content::saved("announcements", id).await?;
    let translations = content::clean(&form.translations, &saved, content::ANNOUNCEMENT)?;

    db::query!(
        "UPDATE announcements SET title = {form.title}, body = {body}, published = {form.published},
            translations = {translations}, updated_at = now()
         WHERE id = {id}"
    )
    .update()
    .await?;
    inertia::flash("success", i18n::t("Announcement saved."))?;

    Ok(Redirect::to("/admin/announcements"))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    db::query!("DELETE FROM announcements WHERE id = {id}").delete().await?;

    Ok(Redirect::to("/admin/announcements"))
}
