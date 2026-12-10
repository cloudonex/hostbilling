//! WHM API 1 (`/json-api/<function>?api.version=1`), authenticated with a WHM API token.

use laravel::http::client;
use serde_json::Value;

use crate::models::{Server, Service};
use crate::services::modules::Account;
use crate::support::catalog::Product;

pub async fn create(server: &Server, service: &Service, product: &Product, email: &str) -> laravel::Result<Account> {
    let domain = service
        .domain
        .clone()
        .ok_or_else(|| laravel::Error::msg("A cPanel account needs a domain."))?;
    let username = username_for(&domain);
    let password = laravel::str::random(16);
    let plan = product
        .module_config
        .get("package")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();

    call(
        server,
        "createacct",
        &[
            ("username", username.as_str()),
            ("domain", domain.as_str()),
            ("password", password.as_str()),
            ("contactemail", email),
            ("plan", plan.as_str()),
        ],
    )
    .await?;

    Ok(Account {
        username: Some(username),
        password: Some(password),
        ip: server.ip_address.clone(),
        remote_id: None,
    })
}

pub async fn suspend(server: &Server, service: &Service, reason: &str) -> laravel::Result<()> {
    let user = account_user(service)?;
    call(server, "suspendacct", &[("user", user), ("reason", reason)])
        .await
        .map(drop)
}

pub async fn unsuspend(server: &Server, service: &Service) -> laravel::Result<()> {
    let user = account_user(service)?;
    call(server, "unsuspendacct", &[("user", user)]).await.map(drop)
}

pub async fn terminate(server: &Server, service: &Service) -> laravel::Result<()> {
    let user = account_user(service)?;
    call(server, "removeacct", &[("user", user)]).await.map(drop)
}

pub async fn test(server: &Server) -> laravel::Result<String> {
    let response = call(server, "version", &[]).await?;
    let version = response["data"]["version"].as_str().unwrap_or("unknown");

    Ok(format!("Connected to WHM {version}."))
}

async fn call(server: &Server, function: &str, params: &[(&str, &str)]) -> laravel::Result<Value> {
    let scheme = if server.secure { "https" } else { "http" };
    let port = server.port.unwrap_or(if server.secure { 2087 } else { 2086 });
    let url = format!("{scheme}://{}:{port}/json-api/{function}", server.hostname);
    let token = server.plain_secret().unwrap_or_default();
    let username = server.username.clone().unwrap_or_else(|| "root".into());

    let mut query: Vec<(&str, &str)> = vec![("api.version", "1")];
    query.extend_from_slice(params);

    let response = client::get(&url)
        .query(query)
        .header("Authorization", format!("whm {username}:{token}"))
        .timeout(std::time::Duration::from_secs(60))
        .await?;

    let body: Value = response.json()?;

    if body["metadata"]["result"].as_i64() != Some(1) {
        let reason = body["metadata"]["reason"]
            .as_str()
            .unwrap_or("WHM rejected the request");
        return Err(laravel::Error::msg(format!("cPanel: {reason}")));
    }

    Ok(body)
}

fn account_user(service: &Service) -> laravel::Result<&str> {
    service
        .username
        .as_deref()
        .ok_or_else(|| laravel::Error::msg("This service has no cPanel username."))
}

/// cPanel usernames: lowercase letters and digits, starting with a letter, at most 16 characters...
fn username_for(domain: &str) -> String {
    let mut name: String = domain
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(8)
        .collect::<String>()
        .to_lowercase();

    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        name.insert(0, 'u');
    }

    let suffix = laravel::str::random(4)
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>();

    format!("{name}{suffix}").chars().take(16).collect()
}
