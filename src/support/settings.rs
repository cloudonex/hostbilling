use laravel::validation::Validate;
use laravel::{crypt, db};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Validate)]
#[serde(default)]
pub struct Settings {
    pub company_name: String,
    pub company_email: String,
    pub company_address: String,
    pub currency: String,
    pub currency_symbol: String,
    pub tax_name: String,
    /// Basis points: 1000 is 10%.
    pub tax_rate: i64,
    pub invoice_prefix: String,
    pub order_prefix: String,
    pub quote_prefix: String,
    pub invoice_due_days: i64,
    pub invoice_generate_days: i64,
    pub suspend_after_days: i64,
    pub terminate_after_days: i64,
    pub stripe_enabled: bool,
    pub stripe_publishable_key: String,
    pub paypal_enabled: bool,
    pub paypal_client_id: String,
    pub paypal_sandbox: bool,
    pub manual_enabled: bool,
    pub manual_title: String,
    pub manual_instructions: String,
    pub affiliate_enabled: bool,
    pub affiliate_commission_kind: String,
    pub affiliate_commission_value: i64,
    pub affiliate_payout_minimum: i64,
    pub domain_monthly_billing: bool,
    pub default_nameservers: Vec<String>,
    /// The language visitors and clients see unless they choose another.
    pub default_locale: String,
    /// The admin panel's language for staff who haven't chosen their own.
    pub admin_locale: String,
    /// Languages visitors and clients may choose; always includes the default.
    pub locales: Vec<String>,
    /// Shows a language switcher on the website. Off: the whole website uses the default language.
    pub language_switcher: bool,
    /// With the switcher on, first-time visitors get their browser's language when it is offered.
    pub detect_browser_language: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            company_name: "CloudOnex Hosting".into(),
            company_email: "billing@example.com".into(),
            company_address: String::new(),
            currency: "USD".into(),
            currency_symbol: "$".into(),
            tax_name: "Tax".into(),
            tax_rate: 0,
            invoice_prefix: "INV-".into(),
            order_prefix: "ORD-".into(),
            quote_prefix: "QT-".into(),
            invoice_due_days: 7,
            invoice_generate_days: 10,
            suspend_after_days: 5,
            terminate_after_days: 30,
            stripe_enabled: false,
            stripe_publishable_key: String::new(),
            paypal_enabled: false,
            paypal_client_id: String::new(),
            paypal_sandbox: true,
            manual_enabled: true,
            manual_title: "Bank transfer".into(),
            manual_instructions:
                "Transfer the invoice total to our bank account and include the invoice number as the reference.".into(),
            affiliate_enabled: true,
            affiliate_commission_kind: "percent".into(),
            affiliate_commission_value: 1000,
            affiliate_payout_minimum: 5000,
            domain_monthly_billing: true,
            default_nameservers: vec!["ns1.example.com".into(), "ns2.example.com".into()],
            default_locale: "en".into(),
            admin_locale: "en".into(),
            locales: vec!["en".into()],
            language_switcher: false,
            detect_browser_language: true,
        }
    }
}

/// Gateway and module credentials, stored encrypted with the application key.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Secrets {
    pub stripe_secret_key: String,
    pub paypal_secret: String,
}

impl Settings {
    /// The languages visitors may pick: the default first, then the other enabled ones that are installed.
    pub fn website_locales(&self) -> Vec<String> {
        let mut locales = vec![self.default_locale.clone()];
        for code in &self.locales {
            if !locales.contains(code) && crate::support::i18n::exists(code) {
                locales.push(code.clone());
            }
        }
        locales
    }
}

pub async fn get() -> laravel::Result<Settings> {
    let value: Option<serde_json::Value> = db::query!("SELECT value FROM settings WHERE key = 'app'")
        .scalar()
        .await?;

    Ok(value
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default())
}

pub async fn put(settings: &Settings) -> laravel::Result<()> {
    let value = serde_json::to_value(settings)?;

    db::query!(
        "INSERT INTO settings (key, value) VALUES ('app', {value})
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value"
    )
    .insert()
    .await?;

    Ok(())
}

pub async fn secrets() -> laravel::Result<Secrets> {
    let value: Option<serde_json::Value> = db::query!("SELECT value FROM settings WHERE key = 'secrets'")
        .scalar()
        .await?;

    let Some(serde_json::Value::String(encrypted)) = value else {
        return Ok(Secrets::default());
    };

    let json = crypt::decrypt_string(&encrypted)?;

    Ok(serde_json::from_str(&json).unwrap_or_default())
}

pub async fn put_secrets(secrets: &Secrets) -> laravel::Result<()> {
    let encrypted = crypt::encrypt_string(&serde_json::to_string(secrets)?)?;
    let value = serde_json::Value::String(encrypted);

    db::query!(
        "INSERT INTO settings (key, value) VALUES ('secrets', {value})
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value"
    )
    .insert()
    .await?;

    Ok(())
}

/// How the support desk behaves. Kept apart from the main settings, which their own page saves whole.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Support {
    /// Closes a ticket this many days after staff answered with no reply from the client; 0 never does.
    pub auto_close_days: i64,
    /// Lets clients attach files to their tickets.
    pub client_attachments: bool,
}

impl Default for Support {
    fn default() -> Self {
        Self {
            auto_close_days: 7,
            client_attachments: true,
        }
    }
}

pub async fn support() -> laravel::Result<Support> {
    let value: Option<serde_json::Value> = db::query!("SELECT value FROM settings WHERE key = 'support'")
        .scalar()
        .await?;

    Ok(value
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default())
}

pub async fn put_support(support: &Support) -> laravel::Result<()> {
    let value = serde_json::to_value(support)?;

    db::query!(
        "INSERT INTO settings (key, value) VALUES ('support', {value})
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value"
    )
    .insert()
    .await?;

    Ok(())
}
