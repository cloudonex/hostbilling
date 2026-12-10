//! Page blocks: the building blocks staff arrange in the page editor.
//!
//! Blocks are stored as JSON (`{ id, type, data }`). The React renderer owns each type's layout;
//! here we only check the types and make every value safe to render.

use std::collections::HashSet;
use std::sync::LazyLock;

use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::support::i18n;

pub const TYPES: &[&str] = &[
    "hero",
    "rich_text",
    "plans",
    "groups",
    "features",
    "domain_search",
    "cta",
    "faq",
    "image",
    "image_text",
    "testimonials",
    "announcements",
    "spacer",
];

/// Blocks whose content comes from the catalog or the news feed, so the page needs that data loaded.
pub const DYNAMIC: &[&str] = &["hero", "plans", "groups", "domain_search", "announcements"];

/// Slugs a page may not take: they are, or may become, application routes and would never be reached.
pub const RESERVED_SLUGS: &[&str] = &[
    "account",
    "admin",
    "announcements",
    "api",
    "assets",
    "billing",
    "build",
    "cart",
    "checkout",
    "client",
    "dashboard",
    "domains",
    "favicon-ico",
    "forgot-password",
    "hosting",
    "index",
    "invoices",
    "knowledgebase",
    "login",
    "logout",
    "media",
    "order",
    "orders",
    "p",
    "password",
    "payments",
    "register",
    "reset-password",
    "services",
    "shop",
    "store",
    "robots-txt",
    "sitemap-xml",
    "status",
    "storage",
    "store",
    "support",
    "tickets",
    "up",
    "webhooks",
];

pub fn is_reserved(slug: &str) -> bool {
    RESERVED_SLUGS.contains(&slug)
}

/// Checks the blocks posted by the editor and returns them with unsafe URLs and markup removed.
pub fn clean(blocks: &[Value]) -> laravel::Result<Value> {
    if blocks.len() > 100 {
        invalid!(blocks => i18n::t("A page can hold at most 100 blocks."));
    }

    let mut cleaned = Vec::with_capacity(blocks.len());

    for block in blocks {
        let kind = block.get("type").and_then(Value::as_str).unwrap_or_default();
        if !TYPES.contains(&kind) {
            invalid!(blocks => i18n::t("The page contains an unknown block type."));
        }

        let id = block
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty() && id.len() <= 64)
            .map(str::to_owned)
            .unwrap_or_else(|| laravel::str::random(12));
        let mut data = sanitize(None, block.get("data").cloned().unwrap_or_else(|| json!({})));
        // Text blocks are written in markdown; the HTML the page shows is made here, once, on save.
        if kind == "rich_text"
            && let Some(markdown) = data.get("markdown").and_then(Value::as_str).map(str::to_owned)
        {
            data["html"] = Value::String(crate::support::markdown::to_html(&markdown));
        }

        cleaned.push(json!({ "id": id, "type": kind, "data": data }));
    }

    Ok(Value::Array(cleaned))
}

pub fn needs_catalog(blocks: &Value) -> bool {
    blocks.as_array().is_some_and(|blocks| {
        blocks
            .iter()
            .any(|block| block["type"].as_str().is_some_and(|kind| DYNAMIC.contains(&kind)))
    })
}

fn sanitize(key: Option<&str>, value: Value) -> Value {
    match value {
        Value::String(text) => match key {
            Some("html") => Value::String(sanitize_html(&text)),
            Some(key) if key.ends_with("url") || key == "image" => Value::String(safe_url(&text).unwrap_or_default()),
            _ => Value::String(text),
        },
        Value::Array(items) => Value::Array(items.into_iter().map(|item| sanitize(key, item)).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, value)| (key.clone(), sanitize(Some(&key), value)))
                .collect(),
        ),
        other => other,
    }
}

/// Keeps links on this site, web, mail and phone links; drops `javascript:` and other schemes.
pub fn safe_url(url: &str) -> Option<String> {
    let url = url.trim();
    let lower = url.to_ascii_lowercase();
    let allowed = ["http://", "https://", "mailto:", "tel:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
        || (url.starts_with('/') && !url.starts_with("//"))
        || url.starts_with('#');

    (allowed && !url.is_empty()).then(|| url.to_owned())
}

static SANITIZER: LazyLock<ammonia::Builder<'static>> = LazyLock::new(|| {
    let mut builder = ammonia::Builder::default();
    builder
        .tags(HashSet::from([
            "p",
            "br",
            "h2",
            "h3",
            "h4",
            "strong",
            "b",
            "em",
            "i",
            "u",
            "s",
            "a",
            "ul",
            "ol",
            "li",
            "blockquote",
            "code",
            "pre",
            "hr",
            "img",
            "mark",
            "del",
            "table",
            "thead",
            "tbody",
            "tr",
            "th",
            "td",
        ]))
        .generic_attributes(HashSet::from(["style"]))
        .tag_attributes(
            [
                ("a", HashSet::from(["href", "target"])),
                ("img", HashSet::from(["src", "alt", "title"])),
            ]
            .into(),
        )
        .url_schemes(HashSet::from(["http", "https", "mailto", "tel"]))
        .link_rel(Some("noopener noreferrer"))
        .attribute_filter(|_, attribute, value| match attribute {
            "style" => text_align(value).map(Into::into),
            "target" => (value == "_blank").then(|| value.into()),
            _ => Some(value.into()),
        });
    builder
});

/// Cleans rich text from the editor down to the formatting it can produce.
pub fn sanitize_html(html: &str) -> String {
    SANITIZER.clean(html).to_string()
}

fn text_align(style: &str) -> Option<String> {
    let value = style.trim().trim_end_matches(';').strip_prefix("text-align:")?.trim();

    ["left", "center", "right", "justify"]
        .contains(&value)
        .then(|| format!("text-align: {value}"))
}

/// The home page a fresh installation starts with.
pub fn default_home() -> Value {
    json!([
        {
            "id": "home-hero",
            "type": "hero",
            "data": {
                "eyebrow": "99.9% uptime guarantee",
                "heading": "Hosting that makes your website fly.",
                "text": "NVMe-powered web hosting, managed WordPress and KVM VPS. Free SSL, daily backups and expert support around the clock.",
                "primary_label": "View plans",
                "primary_url": "/hosting/shared-hosting",
                "secondary_label": "",
                "secondary_url": "",
                "style": "dark",
                "domain_search": true,
                "show_price": true,
                "image": ""
            }
        },
        {
            "id": "home-groups",
            "type": "groups",
            "data": {
                "heading": "Pick the hosting that fits",
                "text": "Every plan includes free SSL, a 30-day money-back guarantee and around-the-clock support."
            }
        },
        {
            "id": "home-features",
            "type": "features",
            "data": {
                "heading": "",
                "text": "",
                "columns": 4,
                "style": "tinted",
                "items": [
                    { "title": "NVMe storage", "text": "Up to 3x faster page loads than SATA SSD hosting." },
                    { "title": "Daily backups", "text": "Restore any file or database with one click." },
                    { "title": "Free migration", "text": "Our team moves your existing site at no cost." },
                    { "title": "Global data centres", "text": "Deploy close to your visitors in the US, EU and Asia." }
                ]
            }
        },
        {
            "id": "home-faq",
            "type": "faq",
            "data": {
                "heading": "Frequently asked questions",
                "items": [
                    { "question": "Can I upgrade my plan later?", "answer": "Yes. Upgrade at any time from your client area and pay only the difference." },
                    { "question": "Do you offer a money-back guarantee?", "answer": "All hosting plans come with a 30-day money-back guarantee." },
                    { "question": "Will you migrate my website?", "answer": "Our team migrates your existing website for free." }
                ]
            }
        },
        {
            "id": "home-news",
            "type": "announcements",
            "data": { "heading": "Latest news", "count": 3 }
        }
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_and_event_handlers_are_removed() {
        let html = sanitize_html(
            r#"<p onclick="x()" style="color:red">Hi<script>alert(1)</script></p><a href="javascript:alert(1)">x</a>"#,
        );

        assert_eq!(html, r#"<p>Hi</p><a rel="noopener noreferrer">x</a>"#);
    }

    #[test]
    fn text_alignment_survives() {
        assert_eq!(
            sanitize_html(r#"<p style="text-align: center">Hi</p>"#),
            r#"<p style="text-align: center">Hi</p>"#
        );
    }

    #[test]
    fn unsafe_block_urls_are_dropped() {
        let blocks = clean(&[
            json!({ "id": "a", "type": "cta", "data": { "button_url": "javascript:alert(1)", "heading": "Go" } }),
        ])
        .unwrap();

        assert_eq!(blocks[0]["data"]["button_url"], "");
        assert_eq!(blocks[0]["data"]["heading"], "Go");
        assert_eq!(safe_url("//evil.example"), None);
        assert_eq!(safe_url("/hosting/vps"), Some("/hosting/vps".into()));
    }
}
