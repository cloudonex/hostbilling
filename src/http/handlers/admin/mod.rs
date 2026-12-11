pub mod affiliates;
pub mod announcements;
pub mod audit_logs;
pub mod billing_runs;
pub mod branding;
pub mod canned_replies;
pub mod catalog;
pub mod clients;
pub mod custom_code;
pub mod dashboard;
pub mod domains;
pub mod feature_settings;
pub mod help_articles;
pub mod help_categories;
pub mod help_sections;
pub mod invoice_pdfs;
pub mod invoices;
pub mod localisation;
pub mod media;
pub mod media_library;
pub mod menus;
pub mod orders;
pub mod pages;
pub mod profile;
pub mod quote_pdfs;
pub mod quotes;
pub mod roles;
pub mod search;
pub mod servers;
pub mod services;
pub mod settings;
pub mod staff;
pub mod support_settings;
pub mod tax_settings;
pub mod ticket_departments;
pub mod tickets;

#[laravel::query]
pub struct Filters {
    pub q: Option<String>,
    pub status: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: i64,
}

impl Filters {
    pub const PER_PAGE: i64 = 25;

    pub fn offset(&self) -> i64 {
        (self.page - 1) * Self::PER_PAGE
    }

    pub fn search(&self) -> Option<String> {
        self.q
            .as_ref()
            .map(|q| q.trim())
            .filter(|q| !q.is_empty())
            .map(|q| format!("%{q}%"))
    }

    pub fn meta(&self, total: i64) -> serde_json::Value {
        serde_json::json!({
            "q": self.q,
            "status": self.status,
            "page": self.page,
            "per_page": Self::PER_PAGE,
            "total": total,
            "pages": ((total + Self::PER_PAGE - 1) / Self::PER_PAGE).max(1),
        })
    }
}

#[derive(serde::Serialize, laravel::db::FromRow)]
pub struct ClientOption {
    pub id: i64,
    pub uuid: laravel::str::Uuid,
    pub name: String,
    pub email: String,
}

pub async fn clients_options() -> laravel::Result<Vec<ClientOption>> {
    laravel::db::query!("SELECT id, uuid, name, email FROM users WHERE role = 'client' ORDER BY name LIMIT 2000")
        .select_as()
        .await
}
