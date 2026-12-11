//! Parts of the app an administrator may switch off. A switched-off feature's pages answer 404 and its links
//! disappear from the website, the client area and the admin panel; its data is kept for when it comes back.

use laravel::db;
use serde::{Deserialize, Serialize};

use crate::support::i18n::tk;
use crate::support::settings;

/// Each feature: its key, name and what switching it off hides.
pub const FEATURES: &[(&str, &str, &str)] = &[
    (
        "affiliates",
        tk("Affiliates"),
        tk("Clients earn commission on the orders they refer, from the Affiliate program page."),
    ),
    (
        "quotes",
        tk("Quotes"),
        tk("Send clients and leads priced proposals they can accept, then turn into invoices."),
    ),
    (
        "tickets",
        tk("Support tickets"),
        tk("Clients open tickets from their client area, and staff answer them in the admin."),
    ),
    (
        "help",
        tk("Help centre"),
        tk("A searchable knowledge base of articles on your website."),
    ),
    (
        "announcements",
        tk("Announcements"),
        tk("News posts on your website, such as new products and maintenance."),
    ),
    (
        "credit",
        tk("Add funds"),
        tk("Clients prepay into their account credit, which pays their invoices."),
    ),
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Features {
    /// Mirrors the older `affiliate_enabled` setting, which the rest of the affiliate code reads.
    #[serde(skip)]
    pub affiliates: bool,
    pub quotes: bool,
    pub tickets: bool,
    pub help: bool,
    pub announcements: bool,
    pub credit: bool,
}

impl Default for Features {
    fn default() -> Self {
        Self {
            affiliates: true,
            quotes: true,
            tickets: true,
            help: true,
            announcements: true,
            credit: true,
        }
    }
}

impl Features {
    /// Every switch, for the frontend's navigation.
    pub fn shared(&self) -> serde_json::Value {
        let map: serde_json::Map<String, serde_json::Value> = FEATURES
            .iter()
            .map(|(key, ..)| (key.to_string(), serde_json::Value::Bool(self.on(key))))
            .collect();
        serde_json::Value::Object(map)
    }

    pub fn on(&self, feature: &str) -> bool {
        match feature {
            "affiliates" => self.affiliates,
            "quotes" => self.quotes,
            "tickets" => self.tickets,
            "help" => self.help,
            "announcements" => self.announcements,
            "credit" => self.credit,
            _ => true,
        }
    }

    /// Whether the page at `path` belongs to a feature that is switched off.
    pub fn hides(&self, path: &str) -> bool {
        feature_of(path).is_some_and(|feature| !self.on(feature))
    }
}

/// The feature whose page `path` is, if any.
pub fn feature_of(path: &str) -> Option<&'static str> {
    let under = |prefix: &str| path == prefix || path.starts_with(&format!("{prefix}/"));
    const PATHS: &[(&str, &[&str])] = &[
        ("affiliates", &["/admin/affiliates", "/client/affiliate"]),
        ("quotes", &["/admin/quotes", "/client/quotes"]),
        (
            "tickets",
            &[
                "/admin/tickets",
                "/admin/ticket-departments",
                "/admin/canned-replies",
                "/admin/support-settings",
                "/client/tickets",
            ],
        ),
        (
            "help",
            &[
                "/help",
                "/admin/help-articles",
                "/admin/help-categories",
                "/admin/help-sections",
            ],
        ),
        ("announcements", &["/announcements", "/admin/announcements"]),
        ("credit", &["/client/credit"]),
    ];

    PATHS
        .iter()
        .find(|(_, prefixes)| prefixes.iter().any(|prefix| under(prefix)))
        .map(|(feature, _)| *feature)
}

pub async fn get() -> laravel::Result<Features> {
    let value: Option<serde_json::Value> = db::query!("SELECT value FROM settings WHERE key = 'features'")
        .scalar()
        .await?;
    let mut features: Features = value
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default();
    features.affiliates = settings::get().await?.affiliate_enabled;

    Ok(features)
}

pub async fn put(features: &Features) -> laravel::Result<()> {
    let value = serde_json::to_value(features)?;
    db::query!(
        "INSERT INTO settings (key, value) VALUES ('features', {value})
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value"
    )
    .insert()
    .await?;

    let mut app = settings::get().await?;
    if app.affiliate_enabled != features.affiliates {
        app.affiliate_enabled = features.affiliates;
        settings::put(&app).await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Features, feature_of};

    #[test]
    fn pages_belong_to_their_feature() {
        assert_eq!(feature_of("/client/quotes/abc"), Some("quotes"));
        assert_eq!(feature_of("/help"), Some("help"));
        assert_eq!(feature_of("/helpful"), None);
        assert_eq!(feature_of("/admin/canned-replies"), Some("tickets"));
        assert_eq!(feature_of("/client/invoices"), None);
    }

    #[test]
    fn only_switched_off_features_are_hidden() {
        let features = Features {
            quotes: false,
            ..Features::default()
        };
        assert!(features.hides("/admin/quotes"));
        assert!(!features.hides("/admin/invoices"));
    }
}
