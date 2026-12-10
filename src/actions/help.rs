//! The help centre: categories hold sections, sections hold articles.
//!
//! Visitors see published articles; those marked for clients only need a sign-in. Staff who manage the help
//! centre can open drafts to preview them, but drafts never appear in lists or search.

use laravel::db;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::Value;

use crate::models::User;
use crate::support::content::{self, Version};
use crate::support::markdown;
use crate::support::permissions::Access;

/// Who is reading: decides which articles show.
#[derive(Clone, Copy, Default)]
pub struct Reader {
    pub signed_in: bool,
    pub editor: bool,
}

impl Reader {
    pub async fn of(user: Option<&User>) -> laravel::Result<Self> {
        let Some(user) = user else {
            return Ok(Self::default());
        };
        let editor = user.is_admin() && Access::of(user).await?.can("help.manage");

        Ok(Self {
            signed_in: true,
            editor,
        })
    }
}

#[derive(Serialize, db::FromRow)]
pub struct Category {
    #[serde(skip)]
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub icon: String,
    pub articles: i64,
    #[serde(skip)]
    #[db(json)]
    pub translations: Value,
}

impl Category {
    fn localize(mut self) -> Self {
        let version = Version::current(&self.translations);
        version.set(&mut self.name, "name");
        version.set_option(&mut self.description, "description");
        self
    }
}

/// An article in a list or search result.
#[derive(Serialize)]
pub struct Listed {
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub section: String,
    pub category: String,
    pub category_slug: String,
}

#[derive(db::FromRow)]
struct ListedRow {
    slug: String,
    title: String,
    body: String,
    #[db(json)]
    translations: Value,
    section_name: String,
    #[db(json)]
    section_translations: Value,
    category_slug: String,
    category_name: String,
    #[db(json)]
    category_translations: Value,
}

impl ListedRow {
    fn listed(self, terms: &[String]) -> Listed {
        let version = Version::current(&self.translations);
        let mut title = self.title;
        let mut body = self.body;
        version.set(&mut title, "title");
        version.set(&mut body, "body");
        let mut section = self.section_name;
        Version::current(&self.section_translations).set(&mut section, "name");
        let mut category = self.category_name;
        Version::current(&self.category_translations).set(&mut category, "name");

        Listed {
            slug: self.slug,
            title,
            excerpt: snippet(&markdown::to_text(&body), terms, 180),
            section,
            category,
            category_slug: self.category_slug,
        }
    }
}

/// A title and where it lives, for links.
#[derive(Serialize, db::FromRow)]
pub struct Link {
    pub slug: String,
    pub title: String,
    #[serde(skip)]
    #[db(json)]
    pub translations: Value,
}

impl Link {
    fn localize(mut self) -> Self {
        Version::current(&self.translations).set(&mut self.title, "title");
        self
    }
}

#[derive(Serialize)]
pub struct SectionArticles {
    pub name: String,
    pub articles: Vec<Link>,
}

#[derive(Serialize, db::FromRow)]
pub struct Article {
    #[serde(skip)]
    pub id: i64,
    #[serde(skip)]
    pub section_id: i64,
    pub slug: String,
    pub title: String,
    pub body: String,
    pub published: bool,
    pub clients_only: bool,
    pub helpful: i32,
    pub not_helpful: i32,
    pub updated_at: Timestamp,
    #[serde(skip)]
    #[db(json)]
    pub translations: Value,
}

impl Article {
    fn localize(mut self) -> Self {
        let version = Version::current(&self.translations);
        version.set(&mut self.title, "title");
        version.set(&mut self.body, "body");
        self.body = markdown::to_html(&self.body);
        self
    }

    /// Plain text for the page's meta description.
    pub fn summary(&self) -> String {
        content::excerpt(&self.body, 160)
    }
}

/// The section and category an article sits in.
#[derive(Serialize, db::FromRow)]
pub struct Trail {
    pub section: String,
    pub category: String,
    pub category_slug: String,
    #[serde(skip)]
    #[db(json)]
    section_translations: Value,
    #[serde(skip)]
    #[db(json)]
    category_translations: Value,
}

/// Categories with something a reader can open, with their article counts.
pub async fn categories(reader: Reader) -> laravel::Result<Vec<Category>> {
    let signed_in = reader.signed_in;
    let categories = db::query!(
        "SELECT c.id, c.slug, c.name, c.description, c.icon, c.translations,
            (SELECT count(*) FROM help_articles a JOIN help_sections s ON s.id = a.section_id
             WHERE s.category_id = c.id AND a.published AND (NOT a.clients_only OR {signed_in})) AS articles
         FROM help_categories c ORDER BY c.sort, c.name"
    )
    .select_as::<Category>()
    .await?;

    Ok(categories
        .into_iter()
        .filter(|category| category.articles > 0)
        .map(Category::localize)
        .collect())
}

pub async fn category(slug: &str) -> laravel::Result<Option<Category>> {
    let category = db::query!(
        "SELECT id, slug, name, description, icon, translations, 0::BIGINT AS articles
         FROM help_categories WHERE slug = {slug}"
    )
    .select_one_as::<Category>()
    .await?;

    Ok(category.map(Category::localize))
}

/// A category's sections, each with the articles a reader may open. Empty sections are left out.
pub async fn sections(category_id: i64, reader: Reader) -> laravel::Result<Vec<SectionArticles>> {
    let signed_in = reader.signed_in;
    let sections: Vec<(i64, String, Value)> = db::query!(
        "SELECT id, name, translations FROM help_sections WHERE category_id = {category_id} ORDER BY sort, name"
    )
    .select_as()
    .await?;
    let articles: Vec<(i64, String, String, Value)> = db::query!(
        "SELECT a.section_id, a.slug, a.title, a.translations FROM help_articles a
         JOIN help_sections s ON s.id = a.section_id
         WHERE s.category_id = {category_id} AND a.published AND (NOT a.clients_only OR {signed_in})
         ORDER BY a.sort, a.title"
    )
    .select_as()
    .await?;

    Ok(sections
        .into_iter()
        .filter_map(|(id, mut name, translations)| {
            let links: Vec<Link> = articles
                .iter()
                .filter(|(section_id, ..)| *section_id == id)
                .map(|(_, slug, title, translations)| {
                    Link {
                        slug: slug.clone(),
                        title: title.clone(),
                        translations: translations.clone(),
                    }
                    .localize()
                })
                .collect();
            Version::current(&translations).set(&mut name, "name");
            (!links.is_empty()).then_some(SectionArticles { name, articles: links })
        })
        .collect())
}

/// Articles staff picked for the help centre's front page.
pub async fn promoted(reader: Reader) -> laravel::Result<Vec<Listed>> {
    let signed_in = reader.signed_in;
    let rows = db::query!(
        "SELECT a.slug, a.title, a.body, a.translations, s.name AS section_name, s.translations AS section_translations,
            c.slug AS category_slug, c.name AS category_name, c.translations AS category_translations
         FROM help_articles a JOIN help_sections s ON s.id = a.section_id JOIN help_categories c ON c.id = s.category_id
         WHERE a.promoted AND a.published AND (NOT a.clients_only OR {signed_in})
         ORDER BY a.sort, a.views DESC LIMIT 6"
    )
    .select_as::<ListedRow>()
    .await?;

    Ok(rows.into_iter().map(|row| row.listed(&[])).collect())
}

/// An article a reader may open: published and, if for clients only, signed in. Editors also see drafts.
pub async fn article(slug: &str, reader: Reader) -> laravel::Result<Option<Article>> {
    let signed_in = reader.signed_in;
    let editor = reader.editor;
    let article = db::query!(
        "SELECT id, section_id, slug, title, body, published, clients_only, helpful, not_helpful, updated_at, translations
         FROM help_articles
         WHERE slug = {slug} AND (published OR {editor}) AND (NOT clients_only OR {signed_in})"
    )
    .select_one_as::<Article>()
    .await?;

    Ok(article.map(Article::localize))
}

pub async fn trail(section_id: i64) -> laravel::Result<Trail> {
    let mut trail = db::query!(
        "SELECT s.name AS section, s.translations AS section_translations,
            c.name AS category, c.slug AS category_slug, c.translations AS category_translations
         FROM help_sections s JOIN help_categories c ON c.id = s.category_id WHERE s.id = {section_id}"
    )
    .select_one_as::<Trail>()
    .await?
    .or_abort(404)?;
    Version::current(&trail.section_translations).set(&mut trail.section, "name");
    Version::current(&trail.category_translations).set(&mut trail.category, "name");

    Ok(trail)
}

/// The other articles in an article's section.
pub async fn siblings(article: &Article, reader: Reader) -> laravel::Result<Vec<Link>> {
    let signed_in = reader.signed_in;
    let (section_id, id) = (article.section_id, article.id);
    let links = db::query!(
        "SELECT slug, title, translations FROM help_articles
         WHERE section_id = {section_id} AND id <> {id} AND published AND (NOT clients_only OR {signed_in})
         ORDER BY sort, title LIMIT 8"
    )
    .select_as::<Link>()
    .await?;

    Ok(links.into_iter().map(Link::localize).collect())
}

/// Words searched for, lowercased. Anything that isn't a letter or digit separates words.
pub fn terms(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .take(8)
        .map(str::to_lowercase)
        .collect()
}

/// Every word must match, as a prefix, so results appear while someone is still typing.
fn ts_query(terms: &[String]) -> String {
    terms
        .iter()
        .map(|term| format!("{term}:*"))
        .collect::<Vec<_>>()
        .join(" & ")
}

/// Any longer word may match, for questions written as a sentence ("How do I create a mailbox?"). Short
/// words would match almost everything as prefixes, so they are left out; ranking puts the best match first.
fn loose_query(terms: &[String]) -> Option<String> {
    let words: Vec<String> = terms
        .iter()
        .filter(|term| term.chars().count() >= 4)
        .map(|term| format!("{term}:*"))
        .collect();
    (!words.is_empty()).then(|| words.join(" | "))
}

/// Articles matching a search in any language, titles ranked above body text. When no article has every
/// word, articles with some of them are offered instead.
pub async fn search(text: &str, reader: Reader, limit: i64) -> laravel::Result<Vec<Listed>> {
    let terms = terms(text);
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    let mut rows = matching(&ts_query(&terms), reader, limit).await?;
    if rows.is_empty()
        && terms.len() > 1
        && let Some(loose) = loose_query(&terms)
    {
        rows = matching(&loose, reader, limit).await?;
    }

    Ok(rows.into_iter().map(|row| row.listed(&terms)).collect())
}

async fn matching(query: &str, reader: Reader, limit: i64) -> laravel::Result<Vec<ListedRow>> {
    let signed_in = reader.signed_in;
    db::query!(
        "SELECT a.slug, a.title, a.body, a.translations, s.name AS section_name, s.translations AS section_translations,
            c.slug AS category_slug, c.name AS category_name, c.translations AS category_translations
         FROM help_articles a JOIN help_sections s ON s.id = a.section_id JOIN help_categories c ON c.id = s.category_id
         WHERE a.search @@ to_tsquery('simple', {query}) AND a.published AND (NOT a.clients_only OR {signed_in})
         ORDER BY ts_rank(a.search, to_tsquery('simple', {query})) DESC, a.views DESC
         LIMIT {limit}"
    )
    .select_as::<ListedRow>()
    .await
}

/// Counts a visit. Staff reading the help centre don't count.
pub async fn record_view(article_id: i64) -> laravel::Result<()> {
    db::query!("UPDATE help_articles SET views = views + 1 WHERE id = {article_id}")
        .update()
        .await?;

    Ok(())
}

/// Records whether an article helped. Voting again changes the earlier vote.
pub async fn vote(article_id: i64, voter: &str, helpful: bool) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO help_article_votes (article_id, voter, helpful) VALUES ({article_id}, {voter}, {helpful})
         ON CONFLICT (article_id, voter) DO UPDATE SET helpful = EXCLUDED.helpful, created_at = now()"
    )
    .insert()
    .await?;
    db::query!(
        "UPDATE help_articles SET
            helpful = (SELECT count(*) FROM help_article_votes WHERE article_id = {article_id} AND helpful),
            not_helpful = (SELECT count(*) FROM help_article_votes WHERE article_id = {article_id} AND NOT helpful)
         WHERE id = {article_id}"
    )
    .update()
    .await?;

    Ok(())
}

pub async fn vote_of(article_id: i64, voter: &str) -> laravel::Result<Option<bool>> {
    db::query!("SELECT helpful FROM help_article_votes WHERE article_id = {article_id} AND voter = {voter}")
        .scalar()
        .await
}

/// About `length` characters of text around the first searched word, or from the start.
pub fn snippet(text: &str, terms: &[String], length: usize) -> String {
    let text: Vec<char> = text.split_whitespace().collect::<Vec<_>>().join(" ").chars().collect();
    let lower: String = text.iter().collect::<String>().to_lowercase();
    let found = terms
        .iter()
        .filter_map(|term| lower.find(term.as_str()))
        .min()
        .map(|byte| lower[..byte].chars().count())
        .filter(|_| lower.chars().count() == text.len());
    let start = found.map_or(0, |at| at.saturating_sub(length / 3));
    let end = (start + length).min(text.len());
    let mut snippet: String = text[start..end].iter().collect();
    if start > 0 {
        snippet.insert(0, '…');
    }
    if end < text.len() {
        snippet.push('…');
    }

    snippet
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_terms_become_prefix_queries() {
        let terms = terms("  Reset my cPanel pass-word!");
        assert_eq!(terms, ["reset", "my", "cpanel", "pass", "word"]);
        assert_eq!(ts_query(&terms[..2]), "reset:* & my:*");
        assert_eq!(
            loose_query(&terms).as_deref(),
            Some("reset:* | cpanel:* | pass:* | word:*")
        );
        assert_eq!(loose_query(&super::terms("how do I")), None);
        assert!(super::terms("' ; -- ").is_empty());
    }

    #[test]
    fn snippets_start_near_the_match() {
        let text = "a ".repeat(100) + "the needle is here " + &"b ".repeat(100);
        let snippet = snippet(&text, &["needle".to_owned()], 60);
        assert!(snippet.starts_with('…') && snippet.ends_with('…'));
        assert!(snippet.contains("needle"));
        assert_eq!(super::snippet("Short text", &[], 60), "Short text");
    }
}
