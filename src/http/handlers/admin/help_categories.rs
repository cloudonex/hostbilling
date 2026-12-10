//! The help centre's structure: categories and the sections inside them.

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::Value;

use super::catalog::slugify;
use crate::support::{content, i18n, keys};

/// Icons a category can show, drawn by the help centre's front page.
pub const ICONS: &[&str] = &[
    "book", "rocket", "card", "server", "globe", "mail", "shield", "user", "cog", "support",
];

#[derive(Serialize, db::FromRow)]
struct CategoryRow {
    #[serde(skip)]
    id: i64,
    uuid: Uuid,
    slug: String,
    name: String,
    description: Option<String>,
    icon: String,
    sort: i32,
    #[db(json)]
    translations: Value,
}

#[derive(Serialize, db::FromRow)]
struct SectionRow {
    #[serde(skip)]
    category_id: i64,
    uuid: Uuid,
    name: String,
    sort: i32,
    articles: i64,
    #[db(json)]
    translations: Value,
}

#[derive(Serialize)]
struct CategoryWithSections {
    #[serde(flatten)]
    category: CategoryRow,
    sections: Vec<SectionRow>,
}

pub async fn index() -> laravel::Result<Page> {
    let categories = db::query!(
        "SELECT id, uuid, slug, name, description, icon, sort, translations FROM help_categories ORDER BY sort, name"
    )
    .select_as::<CategoryRow>()
    .await?;
    let mut sections = db::query!(
        "SELECT s.category_id, s.uuid, s.name, s.sort, s.translations,
            (SELECT COUNT(*) FROM help_articles a WHERE a.section_id = s.id) AS articles
         FROM help_sections s ORDER BY s.sort, s.name"
    )
    .select_as::<SectionRow>()
    .await?;
    let categories: Vec<CategoryWithSections> = categories
        .into_iter()
        .map(|category| {
            let (own, rest) = sections
                .drain(..)
                .partition(|section| section.category_id == category.id);
            sections = rest;
            CategoryWithSections {
                category,
                sections: own,
            }
        })
        .collect();
    let content_languages = content::language_options().await?;

    Ok(inertia::render(
        "Admin/Help/Structure",
        props! { categories, content_languages, icons => ICONS },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CategoryForm {
    #[validate(required, max_length(120))]
    pub name: String,
    #[serde(default)]
    #[validate(max_length(120))]
    pub slug: Option<String>,
    #[serde(default)]
    #[validate(max_length(255))]
    pub description: Option<String>,
    pub icon: String,
    #[serde(default)]
    pub sort: i32,
    #[serde(default)]
    pub translations: Value,
}

pub async fn store(Valid(form): Valid<CategoryForm>) -> laravel::Result<Redirect> {
    let (name, slug, description) = checked(&form, None).await?;
    let translations = content::clean(&form.translations, &Value::Null, content::HELP_CATEGORY)?;

    db::query!(
        "INSERT INTO help_categories (slug, name, description, icon, sort, translations)
         VALUES ({slug}, {name}, {description}, {form.icon}, {form.sort}, {translations})"
    )
    .insert()
    .await?;
    inertia::flash("success", i18n::t("Category added."))?;

    Ok(Redirect::to("/admin/help-categories"))
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<CategoryForm>) -> laravel::Result<Redirect> {
    let id = keys::help_category(key).await?;
    let (name, slug, description) = checked(&form, Some(id)).await?;
    let saved = content::saved("help_categories", id).await?;
    let translations = content::clean(&form.translations, &saved, content::HELP_CATEGORY)?;

    db::query!(
        "UPDATE help_categories SET slug = {slug}, name = {name}, description = {description}, icon = {form.icon},
            sort = {form.sort}, translations = {translations}, updated_at = now()
         WHERE id = {id}"
    )
    .update()
    .await?;
    inertia::flash("success", i18n::t("Category saved."))?;

    Ok(Redirect::to("/admin/help-categories"))
}

pub async fn destroy(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::help_category(key).await?;
    let in_use: Option<bool> = db::query!("SELECT EXISTS (SELECT 1 FROM help_sections WHERE category_id = {id})")
        .scalar()
        .await?;
    if in_use == Some(true) {
        inertia::flash("error", i18n::t("Move or delete this category's sections first."))?;
        return Ok(Redirect::to("/admin/help-categories"));
    }
    db::query!("DELETE FROM help_categories WHERE id = {id}")
        .delete()
        .await?;
    inertia::flash("success", i18n::t("Category deleted."))?;

    Ok(Redirect::to("/admin/help-categories"))
}

async fn checked(form: &CategoryForm, id: Option<i64>) -> laravel::Result<(String, String, Option<String>)> {
    if !ICONS.contains(&form.icon.as_str()) {
        invalid!(icon => i18n::t("Choose one of the listed icons."));
    }
    let typed = form.slug.as_deref().map(str::trim).filter(|slug| !slug.is_empty());
    let slug = slugify(typed.unwrap_or(&form.name));
    if slug.is_empty() {
        invalid!(slug => i18n::t("Enter a URL slug using letters, numbers or dashes."));
    }
    let id = id.unwrap_or(0);
    let taken: Option<bool> =
        db::query!("SELECT EXISTS (SELECT 1 FROM help_categories WHERE slug = {slug} AND id <> {id})")
            .scalar()
            .await?;
    if taken == Some(true) {
        invalid!(slug => i18n::t("Another category already uses this URL."));
    }
    let description = form
        .description
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned);

    Ok((form.name.trim().to_owned(), slug, description))
}
