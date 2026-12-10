//! Per-language versions of admin-written content (products, groups, pages, announcements).
//!
//! Each record keeps its default-language text in its own columns and other languages in a `translations`
//! JSON column: `{"es": {"name": "…", "features": ["…"]}, "ar": {…}}`. A field left blank falls back
//! to the default text. Storefront code applies a version with `localize`; admin screens never do, so
//! staff always edit the default text.

use serde_json::{Map, Value};

use crate::support::blocks;
use crate::support::{i18n, settings};

/// One language's version of a record.
pub struct Version<'a>(Option<&'a Map<String, Value>>);

impl<'a> Version<'a> {
    pub fn of(translations: &'a Value, locale: &str) -> Self {
        Self(translations.get(locale).and_then(Value::as_object))
    }

    /// The current request's language.
    pub fn current(translations: &'a Value) -> Self {
        Self::of(translations, &i18n::current())
    }

    pub fn text(&self, field: &str) -> Option<String> {
        self.0?
            .get(field)?
            .as_str()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    }

    pub fn list(&self, field: &str) -> Option<Vec<String>> {
        let list: Vec<String> = self
            .0?
            .get(field)?
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        (!list.is_empty()).then_some(list)
    }

    pub fn value(&self, field: &str) -> Option<&'a Value> {
        self.0?.get(field)
    }

    pub fn set(&self, target: &mut String, field: &str) {
        if let Some(text) = self.text(field) {
            *target = text;
        }
    }

    pub fn set_option(&self, target: &mut Option<String>, field: &str) {
        if let Some(text) = self.text(field) {
            *target = Some(text);
        }
    }
}

/// How a translatable field is stored and cleaned.
#[derive(Clone, Copy)]
pub enum Field {
    /// Plain text up to this many characters.
    Text(&'static str, usize),
    /// Markdown from the editor; it is sanitized when rendered, like the default text.
    Markdown(&'static str),
    /// A list of short lines, such as product features.
    Lines(&'static str),
    /// Page blocks, cleaned like the default blocks.
    Blocks(&'static str),
    /// Labels and hints of a product's checkout questions, by question key.
    Questions(&'static str),
}

pub const PRODUCT: &[Field] = &[
    Field::Text("name", 255),
    Field::Text("tagline", 255),
    Field::Markdown("description"),
    Field::Lines("features"),
    Field::Text("badge", 40),
    Field::Markdown("delivery_note"),
    Field::Markdown("welcome_email"),
    Field::Questions("fields"),
];
pub const GROUP: &[Field] = &[
    Field::Text("name", 255),
    Field::Text("headline", 255),
    Field::Markdown("description"),
];
pub const PAGE: &[Field] = &[
    Field::Text("title", 255),
    Field::Text("seo_title", 255),
    Field::Text("meta_description", 320),
    Field::Blocks("blocks"),
];
pub const ANNOUNCEMENT: &[Field] = &[Field::Text("title", 255), Field::Markdown("body")];
pub const HELP_CATEGORY: &[Field] = &[Field::Text("name", 120), Field::Text("description", 255)];
pub const HELP_SECTION: &[Field] = &[Field::Text("name", 120)];
pub const HELP_ARTICLE: &[Field] = &[Field::Text("title", 200), Field::Markdown("body")];

/// The longest markdown text kept, in characters: room for a long guide.
pub const MARKDOWN_LIMIT: usize = 100_000;

/// The languages content can be translated into: those the website offers, except its default.
pub async fn languages() -> laravel::Result<Vec<String>> {
    let settings = settings::get().await?;
    let mut offered = settings.website_locales();
    offered.retain(|code| *code != settings.default_locale);
    // Only with the switcher on does anyone see another language.
    Ok(if settings.language_switcher {
        offered
    } else {
        Vec::new()
    })
}

/// The translatable languages as the admin editors show them: code, name and direction.
pub async fn language_options() -> laravel::Result<Vec<Value>> {
    Ok(languages()
        .await?
        .iter()
        .map(|code| serde_json::json!({ "code": code, "name": i18n::name(code), "dir": i18n::direction(code) }))
        .collect())
}

/// A record's saved translations, so a save only replaces the languages the form sent.
pub async fn saved(table: &str, id: i64) -> laravel::Result<Value> {
    let sql = match table {
        "products" => laravel::db::query!("SELECT translations FROM products WHERE id = {id}"),
        "product_groups" => laravel::db::query!("SELECT translations FROM product_groups WHERE id = {id}"),
        "pages" => laravel::db::query!("SELECT translations FROM pages WHERE id = {id}"),
        "announcements" => laravel::db::query!("SELECT translations FROM announcements WHERE id = {id}"),
        "help_categories" => laravel::db::query!("SELECT translations FROM help_categories WHERE id = {id}"),
        "help_sections" => laravel::db::query!("SELECT translations FROM help_sections WHERE id = {id}"),
        "help_articles" => laravel::db::query!("SELECT translations FROM help_articles WHERE id = {id}"),
        _ => return Ok(Value::Null),
    };
    let value: Option<Value> = sql.scalar().await?;

    Ok(value.unwrap_or(Value::Null))
}

/// Keeps only installed languages and known fields, trims text and sanitizes HTML and blocks.
///
/// Languages the form didn't send keep their saved version, so turning a language off doesn't lose work.
pub fn clean(submitted: &Value, saved: &Value, fields: &[Field]) -> laravel::Result<Value> {
    let mut result = saved.as_object().cloned().unwrap_or_default();

    for (code, version) in submitted.as_object().into_iter().flatten() {
        if !i18n::exists(code) {
            continue;
        }
        let Some(version) = version.as_object() else {
            continue;
        };
        let mut cleaned = Map::new();
        for field in fields {
            match *field {
                Field::Text(name, max) => {
                    if let Some(text) = version.get(name).and_then(Value::as_str).map(str::trim)
                        && !text.is_empty()
                    {
                        cleaned.insert(name.into(), Value::String(text.chars().take(max).collect()));
                    }
                }
                Field::Markdown(name) => {
                    if let Some(text) = version.get(name).and_then(Value::as_str).map(str::trim)
                        && !text.is_empty()
                    {
                        cleaned.insert(name.into(), Value::String(text.chars().take(MARKDOWN_LIMIT).collect()));
                    }
                }
                Field::Lines(name) => {
                    let lines: Vec<Value> = version
                        .get(name)
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::trim)
                        .filter(|line| !line.is_empty())
                        .take(50)
                        .map(|line| Value::String(line.chars().take(255).collect()))
                        .collect();
                    if !lines.is_empty() {
                        cleaned.insert(name.into(), Value::Array(lines));
                    }
                }
                Field::Blocks(name) => {
                    if let Some(list) = version.get(name).and_then(Value::as_array)
                        && !list.is_empty()
                    {
                        cleaned.insert(name.into(), blocks::clean(list)?);
                    }
                }
                Field::Questions(name) => {
                    let mut questions = Map::new();
                    for (key, question) in version.get(name).and_then(Value::as_object).into_iter().flatten() {
                        let mut kept = Map::new();
                        for part in ["label", "hint"] {
                            if let Some(text) = question.get(part).and_then(Value::as_str).map(str::trim)
                                && !text.is_empty()
                            {
                                kept.insert(part.into(), Value::String(text.chars().take(255).collect()));
                            }
                        }
                        if !kept.is_empty() {
                            questions.insert(key.chars().take(64).collect(), Value::Object(kept));
                        }
                    }
                    if !questions.is_empty() {
                        cleaned.insert(name.into(), Value::Object(questions));
                    }
                }
            }
        }

        if cleaned.is_empty() {
            result.remove(code);
        } else {
            result.insert(code.clone(), Value::Object(cleaned));
        }
    }

    Ok(Value::Object(result))
}

/// Plain-text start of some HTML, for announcement previews.
pub fn excerpt(html: &str, length: usize) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for character in html.chars() {
        match character {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                text.push(' ');
            }
            _ if !in_tag => text.push(character),
            _ => {}
        }
    }
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    text.chars().take(length).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_version_falls_back_field_by_field() {
        let translations = json!({ "es": { "name": "Alojamiento", "features": [] } });
        let spanish = Version::of(&translations, "es");
        let mut name = "Hosting".to_owned();
        let mut tagline = Some("Fast".to_owned());

        spanish.set(&mut name, "name");
        spanish.set_option(&mut tagline, "tagline");

        assert_eq!(name, "Alojamiento");
        assert_eq!(tagline.as_deref(), Some("Fast"));
        assert_eq!(spanish.list("features"), None);
        assert_eq!(Version::of(&translations, "fr").text("name"), None);
    }

    #[test]
    fn cleaning_keeps_known_languages_and_fields() {
        let saved = json!({ "de": { "name": "Alt" } });
        let submitted = json!({
            "es": { "name": "  Alojamiento ", "secret": "x", "features": ["Rápido", " ", "SSL"] },
            "xx": { "name": "unknown language" },
            "fr": { "name": "" },
        });

        let cleaned = clean(&submitted, &saved, PRODUCT).unwrap();

        assert_eq!(
            cleaned,
            json!({ "de": { "name": "Alt" }, "es": { "name": "Alojamiento", "features": ["Rápido", "SSL"] } })
        );
    }

    #[test]
    fn excerpts_drop_markup() {
        assert_eq!(excerpt("<p>Hola <b>mundo</b></p><p>!</p>", 9), "Hola mund");
    }
}
