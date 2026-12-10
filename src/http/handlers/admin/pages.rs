use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::Value;

use super::catalog::slugify;
use crate::support::content;
use crate::support::i18n;
use crate::support::{blocks, keys};

#[derive(Serialize, db::FromRow)]
struct PageRow {
    id: i64,
    uuid: Uuid,
    slug: String,
    title: String,
    published: bool,
    is_home: bool,
    show_in_header: bool,
    show_in_footer: bool,
    blocks: i32,
    updated_at: Timestamp,
}

#[derive(Serialize, db::FromRow)]
struct EditablePage {
    id: i64,
    uuid: Uuid,
    slug: String,
    title: String,
    seo_title: Option<String>,
    meta_description: Option<String>,
    published: bool,
    is_home: bool,
    show_in_header: bool,
    show_in_footer: bool,
    sort: i32,
    #[db(json)]
    blocks: Value,
    #[db(json)]
    translations: Value,
}

pub async fn index() -> laravel::Result<Page> {
    let pages = db::query!(
        "SELECT id, uuid, slug, title, published, is_home, show_in_header, show_in_footer,
            jsonb_array_length(blocks)::int AS blocks, updated_at
         FROM pages ORDER BY is_home DESC, sort, title"
    )
    .select_as::<PageRow>()
    .await?;
    let reserved = blocks::RESERVED_SLUGS;

    Ok(inertia::render("Admin/Pages/Index", props! { pages, reserved }))
}

pub async fn create() -> laravel::Result<Page> {
    editor(None).await
}

pub async fn edit(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::page(key).await?;
    let page = db::query!(
        "SELECT id, uuid, slug, title, seo_title, meta_description, published, is_home, show_in_header, show_in_footer, sort, blocks,
            translations
         FROM pages WHERE id = {id}"
    )
    .select_one_as::<EditablePage>()
    .await?
    .or_abort(404)?;

    editor(Some(page)).await
}

async fn editor(page: Option<EditablePage>) -> laravel::Result<Page> {
    let context = crate::http::handlers::site::block_context().await?;
    let reserved = blocks::RESERVED_SLUGS;
    let content_languages = content::language_options().await?;

    Ok(inertia::render(
        "Admin/Pages/Edit",
        props! { page, context, reserved, content_languages },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct PageForm {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub slug: Option<String>,
    #[validate(max_length(255))]
    pub seo_title: Option<String>,
    #[validate(max_length(320))]
    pub meta_description: Option<String>,
    pub published: bool,
    pub is_home: bool,
    pub show_in_header: bool,
    pub show_in_footer: bool,
    #[serde(default)]
    pub sort: i32,
    #[serde(default)]
    pub blocks: Vec<Value>,
    /// Other languages' title, SEO fields and blocks.
    #[serde(default)]
    pub translations: Value,
}

pub async fn store(Valid(form): Valid<PageForm>) -> laravel::Result<Redirect> {
    let (slug, blocks) = prepare(&form, None).await?;
    let translations = content::clean(&form.translations, &Value::Null, content::PAGE)?;

    let id = db::transaction(async |tx| {
        if form.is_home {
            db::query!(tx, "UPDATE pages SET is_home = FALSE WHERE is_home").update().await?;
        }

        db::query!(
            tx,
            "INSERT INTO pages (title, slug, seo_title, meta_description, published, is_home, show_in_header, show_in_footer, sort, blocks,
                translations)
             VALUES ({form.title}, {slug}, {form.seo_title}, {form.meta_description}, {form.published}, {form.is_home},
                {form.show_in_header}, {form.show_in_footer}, {form.sort}, {blocks}, {translations}) RETURNING id"
        )
        .insert_returning_id()
        .await
    })
    .await?;

    inertia::flash("success", i18n::t("Page created."))?;

    let key = keys::page_key(id.expect("page id")).await?;

    Ok(Redirect::to(format!("/admin/pages/{key}/edit")))
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<PageForm>) -> laravel::Result<Redirect> {
    let id = keys::page(key).await?;
    let (slug, blocks) = prepare(&form, Some(id)).await?;
    let saved = content::saved("pages", id).await?;
    let translations = content::clean(&form.translations, &saved, content::PAGE)?;

    db::transaction(async |tx| {
        if form.is_home {
            db::query!(tx, "UPDATE pages SET is_home = FALSE WHERE is_home AND id <> {id}")
                .update()
                .await?;
        }

        db::query!(
            tx,
            "UPDATE pages SET title = {form.title}, slug = {slug}, seo_title = {form.seo_title},
                meta_description = {form.meta_description}, published = {form.published}, is_home = {form.is_home},
                show_in_header = {form.show_in_header}, show_in_footer = {form.show_in_footer}, sort = {form.sort},
                blocks = {blocks}, translations = {translations}, updated_at = now()
             WHERE id = {id}"
        )
        .update()
        .await
    })
    .await?;

    inertia::flash("success", i18n::t("Page saved."))?;

    Ok(Redirect::back())
}

pub async fn destroy(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::page(key).await?;
    db::query!("DELETE FROM pages WHERE id = {id}").delete().await?;
    inertia::flash("success", i18n::t("Page deleted."))?;

    Ok(Redirect::to("/admin/pages"))
}

/// Picks a slug that serves at `/{slug}` without shadowing or being shadowed by an app route.
async fn prepare(form: &PageForm, id: Option<i64>) -> laravel::Result<(String, Value)> {
    let slug = slugify(
        form.slug
            .as_deref()
            .filter(|slug| !slug.trim().is_empty())
            .unwrap_or(&form.title),
    );

    if slug.is_empty() {
        invalid!(slug => i18n::t("Enter a URL slug using letters, numbers or dashes."));
    }
    if blocks::is_reserved(&slug) && !form.is_home {
        invalid!(slug => i18n::t_with("\"/:slug\" is used by the site itself. Choose another URL.", &[("slug", &slug)]));
    }

    let id = id.unwrap_or(0);
    let taken: Option<bool> = db::query!("SELECT EXISTS (SELECT 1 FROM pages WHERE slug = {slug} AND id <> {id})")
        .scalar()
        .await?;
    if taken == Some(true) {
        invalid!(slug => i18n::t("Another page already uses this URL."));
    }

    Ok((slug, blocks::clean(&form.blocks)?))
}
