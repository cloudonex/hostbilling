use laravel::db;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Service {
    pub id: i64,
    pub uuid: Uuid,
    pub user_id: i64,
    pub order_id: Option<i64>,
    pub product_id: i64,
    pub server_id: Option<i64>,
    pub domain: Option<String>,
    pub status: String,
    pub billing_cycle: String,
    pub first_amount: i64,
    pub recurring_amount: i64,
    #[db(json)]
    pub options: serde_json::Value,
    pub registration_date: Option<Date>,
    pub next_due_date: Option<Date>,
    pub username: Option<String>,
    #[serde(skip)]
    pub password: Option<String>,
    pub dedicated_ip: Option<String>,
    pub access_details: Option<String>,
    pub suspend_reason: Option<String>,
    pub cancel_requested_at: Option<Timestamp>,
    pub cancel_reason: Option<String>,
    pub admin_notes: Option<String>,
    pub created_at: Timestamp,
    pub quantity: i32,
    #[db(json)]
    pub custom_fields: serde_json::Value,
    #[serde(skip)]
    pub license_key: Option<String>,
    #[serde(skip)]
    pub remote_id: Option<String>,
}

impl Service {
    pub fn plain_license_key(&self) -> Option<String> {
        self.license_key
            .as_deref()
            .and_then(|secret| laravel::crypt::decrypt_string(secret).ok())
    }

    /// The service as clients may see it: staff notes stay private.
    pub fn for_client(&self) -> laravel::Result<serde_json::Value> {
        without_admin_notes(self)
    }

    pub async fn find(id: i64) -> laravel::Result<Option<Self>> {
        db::query!("SELECT * FROM services WHERE id = {id}")
            .select_one_as()
            .await
    }

    pub async fn find_for_user(id: i64, user_id: i64) -> laravel::Result<Option<Self>> {
        db::query!("SELECT * FROM services WHERE id = {id} AND user_id = {user_id}")
            .select_one_as()
            .await
    }

    pub fn plain_password(&self) -> Option<String> {
        self.password
            .as_deref()
            .and_then(|secret| laravel::crypt::decrypt_string(secret).ok())
    }
}

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Domain {
    pub id: i64,
    pub uuid: Uuid,
    pub user_id: i64,
    pub order_id: Option<i64>,
    pub service_id: Option<i64>,
    pub name: String,
    pub tld: String,
    pub kind: String,
    pub registrar: String,
    pub status: String,
    pub years: i32,
    pub billing_cycle: String,
    pub first_amount: i64,
    pub recurring_amount: i64,
    pub registration_date: Option<Date>,
    pub expiry_date: Option<Date>,
    pub next_due_date: Option<Date>,
    pub auto_renew: bool,
    pub privacy: bool,
    #[db(json)]
    pub nameservers: Vec<String>,
    #[serde(skip)]
    pub epp_code: Option<String>,
    pub admin_notes: Option<String>,
    pub created_at: Timestamp,
}

impl Domain {
    /// The domain as clients may see it: staff notes stay private.
    pub fn for_client(&self) -> laravel::Result<serde_json::Value> {
        without_admin_notes(self)
    }

    pub async fn find(id: i64) -> laravel::Result<Option<Self>> {
        db::query!("SELECT * FROM domains WHERE id = {id}")
            .select_one_as()
            .await
    }

    pub async fn find_for_user(id: i64, user_id: i64) -> laravel::Result<Option<Self>> {
        db::query!("SELECT * FROM domains WHERE id = {id} AND user_id = {user_id}")
            .select_one_as()
            .await
    }
}

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Server {
    pub id: i64,
    pub uuid: Uuid,
    pub name: String,
    pub module: String,
    pub hostname: String,
    pub ip_address: Option<String>,
    pub username: Option<String>,
    #[serde(skip)]
    pub secret: Option<String>,
    pub port: Option<i32>,
    pub secure: bool,
    pub max_accounts: Option<i32>,
    #[db(json)]
    pub nameservers: Vec<String>,
    pub active: bool,
}

impl Server {
    pub async fn find(id: i64) -> laravel::Result<Option<Self>> {
        db::query!("SELECT * FROM servers WHERE id = {id}")
            .select_one_as()
            .await
    }

    pub fn plain_secret(&self) -> Option<String> {
        self.secret
            .as_deref()
            .and_then(|secret| laravel::crypt::decrypt_string(secret).ok())
    }
}

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Order {
    pub id: i64,
    pub uuid: Uuid,
    pub number: String,
    pub user_id: i64,
    pub status: String,
    pub coupon_code: Option<String>,
    pub subtotal: i64,
    pub discount: i64,
    pub tax: i64,
    pub total: i64,
    pub invoice_id: Option<i64>,
    pub affiliate_id: Option<i64>,
    pub payment_method: Option<String>,
    pub ip_address: Option<String>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
}

fn without_admin_notes(record: &impl serde::Serialize) -> laravel::Result<serde_json::Value> {
    let mut value = serde_json::to_value(record)?;
    if let Some(object) = value.as_object_mut() {
        object.remove("admin_notes");
    }

    Ok(value)
}
