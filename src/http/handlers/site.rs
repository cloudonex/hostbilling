use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};

use crate::support::content::{self, Version};
use crate::support::i18n;
use crate::support::markdown;
use crate::support::{blocks, catalog};

#[derive(Serialize, db::FromRow)]
pub struct PageLink {
    pub slug: String,
    pub title: String,
    #[serde(skip)]
    #[db(json)]
    pub translations: Value,
}

impl PageLink {
    fn localize(mut self) -> Self {
        Version::current(&self.translations).set(&mut self.title, "title");
        self
    }
}

#[derive(Serialize, db::FromRow)]
pub struct Announcement {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub body: String,
    pub excerpt: String,
    pub published_at: Timestamp,
    #[serde(skip)]
    #[db(json)]
    pub translations: Value,
}

impl Announcement {
    /// The visitor's language, with the markdown body rendered to safe HTML.
    fn localize(mut self) -> Self {
        let version = Version::current(&self.translations);
        version.set(&mut self.title, "title");
        version.set(&mut self.body, "body");
        self.body = markdown::to_html(&self.body);
        self.excerpt = content::excerpt(&self.body, 280);
        self
    }
}

#[derive(Serialize, db::FromRow)]
struct CmsPage {
    id: i64,
    slug: String,
    title: String,
    seo_title: Option<String>,
    meta_description: Option<String>,
    is_home: bool,
    #[db(json)]
    blocks: Value,
    #[serde(skip)]
    #[db(json)]
    translations: Value,
}

impl CmsPage {
    fn localize(mut self) -> Self {
        let translations = std::mem::take(&mut self.translations);
        let version = Version::current(&translations);
        version.set(&mut self.title, "title");
        version.set_option(&mut self.seo_title, "seo_title");
        version.set_option(&mut self.meta_description, "meta_description");
        if let Some(blocks) = version
            .value("blocks")
            .filter(|blocks| blocks.as_array().is_some_and(|list| !list.is_empty()))
        {
            self.blocks = blocks.clone();
        }
        self
    }
}

pub async fn home() -> laravel::Result<Page> {
    let page = db::query!(
        "SELECT id, slug, title, seo_title, meta_description, is_home, blocks, translations FROM pages WHERE is_home AND published"
    )
    .select_one_as::<CmsPage>()
    .await?
    .unwrap_or_else(|| CmsPage {
        id: 0,
        slug: String::new(),
        title: i18n::t("Web hosting, VPS and domains"),
        seo_title: None,
        meta_description: None,
        is_home: true,
        blocks: blocks::default_home(),
        translations: Value::Null,
    });

    render(page).await
}

/// The web fallback: any single-segment URL that no route or public file claimed may be a CMS page.
pub async fn page(request: Request) -> laravel::Result<Response> {
    let path = request.path().trim_matches('/').to_owned();

    if let Some(slug) = path.strip_prefix("p/").filter(|slug| !slug.contains('/')) {
        return Ok(Redirect::to(format!("/{slug}")).permanent().into_response());
    }
    if path.is_empty() || path.contains('/') {
        return Err(laravel::abort(404));
    }

    let page = db::query!(
        "SELECT id, slug, title, seo_title, meta_description, is_home, blocks, translations FROM pages WHERE slug = {path} AND published"
    )
    .select_one_as::<CmsPage>()
    .await?
    .or_abort(404)?;

    if page.is_home {
        return Ok(Redirect::to("/").permanent().into_response());
    }

    Ok(render(page).await?.into_response())
}

async fn render(page: CmsPage) -> laravel::Result<Page> {
    let page = page.localize();
    let context = if blocks::needs_catalog(&page.blocks) {
        block_context().await?
    } else {
        Value::Null
    };

    Ok(inertia::render("Site/Page", props! { page, context }))
}

/// Catalog and news data for blocks that show live content.
pub async fn block_context() -> laravel::Result<Value> {
    let groups = catalog::visible_groups().await?;
    let products = catalog::cards(None).await?;
    let tlds: Vec<catalog::Tld> = catalog::tlds()
        .await?
        .into_iter()
        .filter(|tld| tld.featured)
        .take(6)
        .collect();
    let announcements = latest_announcements(6).await?;

    Ok(json!({ "groups": groups, "products": products, "tlds": tlds, "announcements": announcements }))
}

async fn latest_announcements(limit: i64) -> laravel::Result<Vec<Announcement>> {
    db::query!(
        "SELECT id, slug, title, body, '' AS excerpt, published_at,
                translations
         FROM announcements WHERE published ORDER BY published_at DESC LIMIT {limit}"
    )
    .select_as::<Announcement>()
    .await
    .map(|list| list.into_iter().map(Announcement::localize).collect())
}

/// A product group, at `/hosting/{slug}` for hosting and `/store/{slug}` for everything else.
pub async fn group(Params(slug): Params<String>, request: Request) -> laravel::Result<Response> {
    let group = db::query!(
        "SELECT id, name, slug, headline, description, sort, hidden, storefront, translations FROM product_groups WHERE slug = {slug}"
    )
    .select_one_as::<catalog::Group>()
    .await?
    .or_abort(404)?;
    let mut group = group;
    group.localize();

    if request.path() != group.url() {
        return Ok(Redirect::to(group.url()).permanent().into_response());
    }

    let products = catalog::cards(Some(group.id)).await?;
    let groups = catalog::visible_groups().await?;
    let description = markdown::to_html_option(group.description.as_deref());

    Ok(inertia::render("Store/Group", props! { group, groups, products, description }).into_response())
}

pub async fn announcements() -> laravel::Result<Page> {
    let announcements = latest_announcements(50).await?;

    Ok(inertia::render("Site/Announcements", props! { announcements }))
}

pub async fn announcement(Params(slug): Params<String>) -> laravel::Result<Page> {
    let announcement = db::query!(
        "SELECT id, slug, title, body, '' AS excerpt, published_at, translations
         FROM announcements WHERE slug = {slug} AND published"
    )
    .select_one_as::<Announcement>()
    .await?
    .or_abort(404)?
    .localize();

    Ok(inertia::render("Site/Announcement", props! { announcement }))
}

pub async fn footer_pages() -> laravel::Result<Vec<PageLink>> {
    let links: Vec<PageLink> = db::query!(
        "SELECT slug, title, translations FROM pages WHERE published AND show_in_footer AND NOT is_home ORDER BY sort, title"
    )
    .select_as()
    .await?;

    Ok(links.into_iter().map(PageLink::localize).collect())
}

pub async fn header_pages() -> laravel::Result<Vec<PageLink>> {
    let links: Vec<PageLink> = db::query!(
        "SELECT slug, title, translations FROM pages WHERE published AND show_in_header AND NOT is_home ORDER BY sort, title"
    )
    .select_as()
    .await?;

    Ok(links.into_iter().map(PageLink::localize).collect())
}
