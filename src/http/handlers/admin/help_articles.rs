//! Writing help centre articles.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

use super::catalog::slugify;
use crate::models::User;
use crate::support::{content, i18n, keys};

const PER_PAGE: i64 = 25;

#[laravel::query]
pub struct ArticleFilters {
    pub q: Option<String>,
    pub category: Option<Uuid>,
    /// `published` or `draft`.
    pub status: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: i64,
}

#[derive(Serialize, db::FromRow)]
struct ArticleRow {
    uuid: Uuid,
    slug: String,
    title: String,
    section: String,
    category: String,
    published: bool,
    promoted: bool,
    clients_only: bool,
    views: i64,
    helpful: i32,
    not_helpful: i32,
    updated_at: Timestamp,
}

#[derive(Serialize, db::FromRow)]
struct ArticleDetails {
    uuid: Uuid,
    slug: String,
    section: Uuid,
    title: String,
    body: String,
    published: bool,
    promoted: bool,
    clients_only: bool,
    sort: i32,
    views: i64,
    helpful: i32,
    not_helpful: i32,
    #[db(json)]
    translations: Value,
}

#[derive(Serialize, db::FromRow)]
pub struct SectionOption {
    pub uuid: Uuid,
    pub name: String,
    pub category: String,
}

pub async fn index(Query(filters): Query<ArticleFilters>) -> laravel::Result<Page> {
    let search = filters
        .q
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(|q| format!("%{q}%"));
    let category = filters.category;
    let published = match filters.status.as_deref() {
        Some("published") => Some(true),
        Some("draft") => Some(false),
        _ => None,
    };
    let offset = (filters.page - 1) * PER_PAGE;

    let articles = db::query!(
        "SELECT a.uuid, a.slug, a.title, s.name AS section, c.name AS category, a.published, a.promoted,
            a.clients_only, a.views, a.helpful, a.not_helpful, a.updated_at
         FROM help_articles a JOIN help_sections s ON s.id = a.section_id JOIN help_categories c ON c.id = s.category_id
         WHERE ({search}::text IS NULL OR a.title ILIKE {search} OR a.body ILIKE {search})
           AND ({category}::uuid IS NULL OR c.uuid = {category})
           AND ({published}::boolean IS NULL OR a.published = {published})
         ORDER BY a.updated_at DESC
         LIMIT {PER_PAGE} OFFSET {offset}"
    )
    .select_as::<ArticleRow>()
    .await?;
    let total: i64 = db::query!(
        "SELECT COUNT(*) FROM help_articles a JOIN help_sections s ON s.id = a.section_id
         JOIN help_categories c ON c.id = s.category_id
         WHERE ({search}::text IS NULL OR a.title ILIKE {search} OR a.body ILIKE {search})
           AND ({category}::uuid IS NULL OR c.uuid = {category})
           AND ({published}::boolean IS NULL OR a.published = {published})"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    let stats: (i64, i64, i64, i64, i64) = db::query!(
        "SELECT COUNT(*) FILTER (WHERE published), COUNT(*) FILTER (WHERE NOT published),
            COALESCE(SUM(views), 0)::BIGINT, COALESCE(SUM(helpful), 0)::BIGINT, COALESCE(SUM(not_helpful), 0)::BIGINT
         FROM help_articles"
    )
    .select_one_as()
    .await?
    .unwrap_or_default();
    let stats = json!({
        "published": stats.0,
        "drafts": stats.1,
        "views": stats.2,
        "helpful": stats.3,
        "not_helpful": stats.4,
    });
    let categories: Vec<(Uuid, String)> = db::query!("SELECT uuid, name FROM help_categories ORDER BY sort, name")
        .select_as()
        .await?;
    let categories: Vec<Value> = categories
        .into_iter()
        .map(|(uuid, name)| json!({ "uuid": uuid, "name": name }))
        .collect();
    let meta = json!({
        "q": filters.q,
        "category": filters.category,
        "status": filters.status,
        "page": filters.page,
        "per_page": PER_PAGE,
        "total": total,
        "pages": ((total + PER_PAGE - 1) / PER_PAGE).max(1),
    });

    Ok(inertia::render(
        "Admin/Help/Articles",
        props! { articles, stats, categories, meta },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    let article: Option<ArticleDetails> = None;
    let sections = section_options().await?;
    let content_languages = content::language_options().await?;

    Ok(inertia::render(
        "Admin/Help/ArticleEditor",
        props! { article, sections, content_languages },
    ))
}

pub async fn edit(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let article = db::query!(
        "SELECT a.uuid, a.slug, s.uuid AS section, a.title, a.body, a.published, a.promoted, a.clients_only, a.sort,
            a.views, a.helpful, a.not_helpful, a.translations
         FROM help_articles a JOIN help_sections s ON s.id = a.section_id WHERE a.uuid = {key}"
    )
    .select_one_as::<ArticleDetails>()
    .await?
    .or_abort(404)?;
    let sections = section_options().await?;
    let content_languages = content::language_options().await?;

    Ok(inertia::render(
        "Admin/Help/ArticleEditor",
        props! { article, sections, content_languages },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ArticleForm {
    #[validate(required, max_length(200))]
    pub title: String,
    #[serde(default)]
    #[validate(max_length(160))]
    pub slug: Option<String>,
    pub section: Uuid,
    /// Markdown.
    #[serde(default)]
    #[validate(max_length(100000))]
    pub body: String,
    pub published: bool,
    pub promoted: bool,
    pub clients_only: bool,
    #[serde(default)]
    pub sort: i32,
    #[serde(default)]
    pub translations: Value,
}

pub async fn store(
    Authenticated(me): Authenticated<User>,
    Valid(form): Valid<ArticleForm>,
) -> laravel::Result<Redirect> {
    let section_id = keys::help_section(form.section).await?;
    let slug = unique_slug(&form, None).await?;
    let title = form.title.trim();
    let body = form.body.trim();
    let translations = content::clean(&form.translations, &Value::Null, content::HELP_ARTICLE)?;
    let author_id = me.id as i64;

    let key: Uuid = db::query!(
        "INSERT INTO help_articles (slug, section_id, title, body, published, promoted, clients_only, sort, author_id,
            translations, published_at)
         VALUES ({slug}, {section_id}, {title}, {body}, {form.published}, {form.promoted}, {form.clients_only},
            {form.sort}, {author_id}, {translations}, CASE WHEN {form.published} THEN now() END)
         RETURNING uuid"
    )
    .scalar()
    .await?
    .or_abort(500)?;
    inertia::flash("success", i18n::t("Article saved."))?;

    Ok(Redirect::to(format!("/admin/help-articles/{key}/edit")))
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<ArticleForm>) -> laravel::Result<Redirect> {
    let id = keys::help_article(key).await?;
    let section_id = keys::help_section(form.section).await?;
    let slug = unique_slug(&form, Some(id)).await?;
    let title = form.title.trim();
    let body = form.body.trim();
    let saved = content::saved("help_articles", id).await?;
    let translations = content::clean(&form.translations, &saved, content::HELP_ARTICLE)?;

    db::query!(
        "UPDATE help_articles SET slug = {slug}, section_id = {section_id}, title = {title}, body = {body},
            published = {form.published}, promoted = {form.promoted}, clients_only = {form.clients_only},
            sort = {form.sort}, translations = {translations}, updated_at = now(),
            published_at = CASE WHEN {form.published} THEN COALESCE(published_at, now()) END
         WHERE id = {id}"
    )
    .update()
    .await?;
    inertia::flash("success", i18n::t("Article saved."))?;

    Ok(Redirect::to(format!("/admin/help-articles/{key}/edit")))
}

pub async fn destroy(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::help_article(key).await?;
    db::query!("DELETE FROM help_articles WHERE id = {id}").delete().await?;
    inertia::flash("success", i18n::t("Article deleted."))?;

    Ok(Redirect::to("/admin/help-articles"))
}

pub async fn section_options() -> laravel::Result<Vec<SectionOption>> {
    db::query!(
        "SELECT s.uuid, s.name, c.name AS category FROM help_sections s
         JOIN help_categories c ON c.id = s.category_id ORDER BY c.sort, c.name, s.sort, s.name"
    )
    .select_as::<SectionOption>()
    .await
}

/// The slug asked for, or one made from the title. A title already in use gets a short suffix; a slug typed
/// by hand that is taken is refused, so links someone chose don't quietly change.
async fn unique_slug(form: &ArticleForm, id: Option<i64>) -> laravel::Result<String> {
    let typed = form.slug.as_deref().map(str::trim).filter(|slug| !slug.is_empty());
    let mut slug = slugify(typed.unwrap_or(&form.title));
    if slug.is_empty() {
        invalid!(slug => i18n::t("Enter a URL slug using letters, numbers or dashes."));
    }
    let id = id.unwrap_or(0);
    if slug_taken(&slug, id).await? {
        if typed.is_some() {
            invalid!(slug => i18n::t("Another article already uses this URL."));
        }
        slug = format!("{slug}-{}", laravel::str::random(4).to_lowercase());
    }

    Ok(slug)
}

async fn slug_taken(slug: &str, id: i64) -> laravel::Result<bool> {
    let taken: Option<bool> =
        db::query!("SELECT EXISTS (SELECT 1 FROM help_articles WHERE slug = {slug} AND id <> {id})")
            .scalar()
            .await?;

    Ok(taken == Some(true))
}
