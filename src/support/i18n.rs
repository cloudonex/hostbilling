//! Translations keyed by their English text, from `lang/{code}.json`.
//!
//! English needs no translations, so a missing key falls back to the key itself. The files are compiled
//! into the binary; `node scripts/i18n.mjs` refreshes `lang/en.json` with every key the app uses.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::OnceLock;

use laravel::context;
use serde::Serialize;

pub const FALLBACK: &str = "en";

const FILES: &[(&str, &str)] = &[
    ("en", include_str!("../../lang/en.json")),
    ("es", include_str!("../../lang/es.json")),
    ("fr", include_str!("../../lang/fr.json")),
    ("de", include_str!("../../lang/de.json")),
    ("pt", include_str!("../../lang/pt.json")),
    ("bn", include_str!("../../lang/bn.json")),
    ("ar", include_str!("../../lang/ar.json")),
];

/// The key holding a language's own name, such as "Español".
const NAME_KEY: &str = "_language";
/// The key holding `rtl` for languages written right to left.
const DIRECTION_KEY: &str = "_direction";

struct Catalogue {
    code: &'static str,
    name: String,
    rtl: bool,
    messages: HashMap<String, String>,
}

fn catalogues() -> &'static [Catalogue] {
    static CATALOGUES: OnceLock<Vec<Catalogue>> = OnceLock::new();

    CATALOGUES.get_or_init(|| {
        FILES
            .iter()
            .map(|(code, json)| {
                let mut messages: HashMap<String, String> =
                    serde_json::from_str(json).unwrap_or_else(|error| panic!("lang/{code}.json is invalid: {error}"));
                let name = messages.remove(NAME_KEY).unwrap_or_else(|| (*code).to_owned());
                let rtl = messages
                    .remove(DIRECTION_KEY)
                    .is_some_and(|direction| direction == "rtl");
                messages.retain(|key, value| !value.is_empty() && !key.starts_with('_'));
                Catalogue {
                    code,
                    name,
                    rtl,
                    messages,
                }
            })
            .collect()
    })
}

fn catalogue(code: &str) -> Option<&'static Catalogue> {
    catalogues().iter().find(|catalogue| catalogue.code == code)
}

#[derive(Clone, Debug, Serialize)]
pub struct Language {
    pub code: String,
    pub name: String,
    /// `rtl` or `ltr`.
    pub dir: &'static str,
    /// The share of the app's text this language translates, from 0 to 100.
    pub coverage: u8,
}

/// Every installed language, English first.
pub fn languages() -> Vec<Language> {
    let english = &catalogues()[0].messages;

    catalogues()
        .iter()
        .map(|catalogue| {
            let done = english
                .keys()
                .filter(|key| catalogue.messages.contains_key(*key))
                .count();
            Language {
                code: catalogue.code.to_owned(),
                name: catalogue.name.clone(),
                dir: if catalogue.rtl { "rtl" } else { "ltr" },
                coverage: if catalogue.code == FALLBACK || english.is_empty() {
                    100
                } else {
                    (done * 100 / english.len()) as u8
                },
            }
        })
        .collect()
}

pub fn exists(code: &str) -> bool {
    catalogue(code).is_some()
}

/// `rtl` for languages written right to left, otherwise `ltr`.
pub fn direction(code: &str) -> &'static str {
    if catalogue(code).is_some_and(|catalogue| catalogue.rtl) {
        "rtl"
    } else {
        "ltr"
    }
}

pub fn name(code: &str) -> String {
    catalogue(code).map_or_else(|| code.to_owned(), |catalogue| catalogue.name.clone())
}

/// The language of the current request, job or command.
///
/// Outside the application (a plain unit test, a bare `tokio::spawn`) there is no context, so English.
pub fn current() -> String {
    if context::Context::current().is_none() {
        return FALLBACK.to_owned();
    }
    context::get_hidden::<String>("locale").unwrap_or_else(|| FALLBACK.to_owned())
}

pub fn set(code: &str) {
    if context::Context::current().is_some() {
        context::add_hidden("locale", code.to_owned());
    }
}

/// Runs `build` in another language, such as an email's recipient's, then switches back.
pub fn using<T>(code: &str, build: impl FnOnce() -> T) -> T {
    let previous = current();
    set(code);
    let value = build();
    set(&previous);
    value
}

/// The translations the frontend needs; English needs none.
pub fn messages(code: &str) -> HashMap<String, String> {
    match catalogue(code) {
        Some(catalogue) if catalogue.code != FALLBACK => catalogue.messages.clone(),
        _ => HashMap::new(),
    }
}

/// Marks text kept in a constant as a translation key; translate it with `t` where it is shown.
pub const fn tk(key: &'static str) -> &'static str {
    key
}

/// The language to email a user in: their own choice when they may have one, else the site's.
pub async fn for_user(user_id: i64) -> laravel::Result<String> {
    let settings = crate::support::settings::get().await?;
    let row: Option<(Option<String>, String)> =
        laravel::db::query!("SELECT locale, role FROM users WHERE id = {user_id}")
            .select_one_as()
            .await?;
    let Some((locale, role)) = row else {
        return Ok(settings.default_locale);
    };

    let allowed = |code: &String| {
        if role == "admin" {
            exists(code)
        } else {
            settings.language_switcher && settings.website_locales().contains(code)
        }
    };

    Ok(locale.filter(allowed).unwrap_or(if role == "admin" {
        settings.admin_locale
    } else {
        settings.default_locale
    }))
}

/// The language for emails to the company's own inbox.
pub async fn for_staff() -> laravel::Result<String> {
    Ok(crate::support::settings::get().await?.admin_locale)
}

/// Translates English text into the current language.
pub fn t(key: &str) -> String {
    translate(&current(), key)
}

/// Translates text with `:name` placeholders, filling them in after translating.
pub fn t_with(key: &str, replacements: &[(&str, &dyn Display)]) -> String {
    let mut text = t(key);
    let mut replacements = replacements.to_vec();
    // Longer names first, so `:count` never eats the start of `:counter`.
    replacements.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    for (name, value) in replacements {
        text = text.replace(&format!(":{name}"), &value.to_string());
    }
    text
}

pub fn translate(code: &str, key: &str) -> String {
    catalogue(code)
        .and_then(|catalogue| catalogue.messages.get(key))
        .cloned()
        .unwrap_or_else(|| key.to_owned())
}

/// Picks the best of `offered` for an `Accept-Language` header, such as `pt-BR,pt;q=0.9,en;q=0.8`.
pub fn negotiate(header: &str, offered: &[String]) -> Option<String> {
    let mut wanted: Vec<(f32, String)> = header
        .split(',')
        .filter_map(|part| {
            let mut pieces = part.trim().split(';');
            let tag = pieces.next()?.trim().to_lowercase();
            let quality = pieces
                .find_map(|piece| piece.trim().strip_prefix("q=").and_then(|q| q.parse().ok()))
                .unwrap_or(1.0);
            (!tag.is_empty() && quality > 0.0).then_some((quality, tag))
        })
        .collect();
    wanted.sort_by(|a, b| b.0.total_cmp(&a.0));

    wanted.into_iter().find_map(|(_, tag)| {
        let primary = tag.split('-').next().unwrap_or(&tag).to_owned();
        offered
            .iter()
            .find(|code| code.eq_ignore_ascii_case(&tag) || code.eq_ignore_ascii_case(&primary))
            .cloned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browsers_get_their_best_offered_language() {
        let offered = vec!["en".to_owned(), "pt".to_owned(), "fr".to_owned()];

        assert_eq!(negotiate("pt-BR,pt;q=0.9,en;q=0.8", &offered).as_deref(), Some("pt"));
        assert_eq!(negotiate("de-DE, fr;q=0.5", &offered).as_deref(), Some("fr"));
        assert_eq!(negotiate("de-DE", &offered), None);
        assert_eq!(negotiate("en;q=0, fr", &offered).as_deref(), Some("fr"));
    }
}
