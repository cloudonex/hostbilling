//! Sections group a category's articles.

use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::Value;

use crate::support::{content, i18n, keys};

#[laravel::input]
#[validate(authenticated)]
pub struct SectionForm {
    pub category: Uuid,
    #[validate(required, max_length(120))]
    pub name: String,
    #[serde(default)]
    pub sort: i32,
    #[serde(default)]
    pub translations: Value,
}

pub async fn store(Valid(form): Valid<SectionForm>) -> laravel::Result<Redirect> {
    let category_id = keys::help_category(form.category).await?;
    let name = form.name.trim();
    let translations = content::clean(&form.translations, &Value::Null, content::HELP_SECTION)?;

    db::query!(
        "INSERT INTO help_sections (category_id, name, sort, translations)
         VALUES ({category_id}, {name}, {form.sort}, {translations})"
    )
    .insert()
    .await?;
    inertia::flash("success", i18n::t("Section added."))?;

    Ok(Redirect::to("/admin/help-categories"))
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<SectionForm>) -> laravel::Result<Redirect> {
    let id = keys::help_section(key).await?;
    let category_id = keys::help_category(form.category).await?;
    let name = form.name.trim();
    let saved = content::saved("help_sections", id).await?;
    let translations = content::clean(&form.translations, &saved, content::HELP_SECTION)?;

    db::query!(
        "UPDATE help_sections SET category_id = {category_id}, name = {name}, sort = {form.sort},
            translations = {translations}, updated_at = now()
         WHERE id = {id}"
    )
    .update()
    .await?;
    inertia::flash("success", i18n::t("Section saved."))?;

    Ok(Redirect::to("/admin/help-categories"))
}

pub async fn destroy(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::help_section(key).await?;
    let in_use: Option<bool> = db::query!("SELECT EXISTS (SELECT 1 FROM help_articles WHERE section_id = {id})")
        .scalar()
        .await?;
    if in_use == Some(true) {
        inertia::flash("error", i18n::t("Move or delete this section's articles first."))?;
        return Ok(Redirect::to("/admin/help-categories"));
    }
    db::query!("DELETE FROM help_sections WHERE id = {id}").delete().await?;
    inertia::flash("success", i18n::t("Section deleted."))?;

    Ok(Redirect::to("/admin/help-categories"))
}
