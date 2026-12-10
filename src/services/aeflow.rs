//! Aeflow (https://aeflow.com): each service is an application on one of the panel's servers, created from a
//! public GitHub repository's deploy.aeflow.json and deployed at once. A server here stands for one Aeflow
//! server: `hostname` is the panel's address, `username` the Aeflow server's id and the secret an API token of
//! the team that owns it.

use std::collections::BTreeMap;

use laravel::http::client;
use serde_json::{Value, json};

use crate::models::{Server, Service};
use crate::services::modules::Account;
use crate::support::catalog::Product;

/// What the client area shows about the application, read from Aeflow when the page opens.
pub struct Status {
    pub status: String,
    pub paused: bool,
    pub deployed: bool,
    pub welcome: Option<(String, String)>,
}

pub async fn create(server: &Server, service: &Service, product: &Product) -> laravel::Result<Account> {
    let domain = service
        .domain
        .clone()
        .ok_or_else(|| laravel::Error::msg("An Aeflow application needs a domain."))?;
    let (repository, branch) = source(product)?;

    let outline = call(
        server,
        "GET",
        &format!(
            "/repository-manifest?repository={}&branch={}",
            encode(&repository),
            encode(&branch)
        ),
        None,
    )
    .await?;
    if let Some(error) = outline["error"].as_str() {
        return Err(laravel::Error::msg(format!("Aeflow: {error}")));
    }
    let kind = outline["plan"]["kind"]
        .as_str()
        .ok_or_else(|| laravel::Error::msg("Aeflow: the repository has no usable deploy.aeflow.json."))?
        .to_owned();

    let created = call(
        server,
        "POST",
        "/applications",
        Some(json!({
            "server_id": server_id(server)?,
            "domain": domain,
            "kind": kind,
            "repository": repository,
            "branch": branch,
            "apply_manifest": true,
            "deploy": true,
            "inputs": answers(service),
        })),
    )
    .await?;
    let id = created["application"]["id"]
        .as_str()
        .ok_or_else(|| laravel::Error::msg("Aeflow didn't say which application it created."))?;

    Ok(Account {
        username: None,
        password: None,
        ip: server.ip_address.clone(),
        remote_id: Some(id.to_owned()),
    })
}

pub async fn suspend(server: &Server, service: &Service) -> laravel::Result<()> {
    call(
        server,
        "POST",
        &format!("/applications/{}/pause", remote_id(service)?),
        None,
    )
    .await
    .map(drop)
}

pub async fn unsuspend(server: &Server, service: &Service) -> laravel::Result<()> {
    call(
        server,
        "DELETE",
        &format!("/applications/{}/pause", remote_id(service)?),
        None,
    )
    .await
    .map(drop)
}

/// Deletes the application and its files. One already gone counts as done.
pub async fn terminate(server: &Server, service: &Service) -> laravel::Result<()> {
    match send(
        server,
        "DELETE",
        &format!("/applications/{}", remote_id(service)?),
        None,
    )
    .await?
    {
        (404, _) => Ok(()),
        (_, result) => result.map(drop),
    }
}

pub async fn status(server: &Server, service: &Service) -> laravel::Result<Status> {
    let body = call(server, "GET", &format!("/applications/{}", remote_id(service)?), None).await?;
    let application = &body["application"];
    let welcome = application["welcome"]["url"].as_str().map(|url| {
        let label = application["welcome"]["label"].as_str().unwrap_or("Get started");
        (label.to_owned(), url.to_owned())
    });

    Ok(Status {
        status: application["status"].as_str().unwrap_or("unknown").to_owned(),
        paused: application["paused"].as_bool().unwrap_or(false),
        deployed: !application["current_deployment"].is_null(),
        welcome,
    })
}

pub async fn test(server: &Server) -> laravel::Result<String> {
    let body = call(server, "GET", &format!("/servers/{}", server_id(server)?), None).await?;
    let name = body["server"]["name"].as_str().unwrap_or("?");
    let status = body["server"]["status"].as_str().unwrap_or("unknown");

    Ok(format!("Connected to Aeflow: server {name} is {status}."))
}

/// The product's repository, as `https://github.com/owner/name`, with `#branch` for a branch other than main.
fn source(product: &Product) -> laravel::Result<(String, String)> {
    let package = product
        .module_config
        .get("package")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| laravel::Error::msg("The product has no repository for Aeflow."))?;
    let (repository, branch) = package.split_once('#').unwrap_or((package, "main"));

    Ok((repository.trim().to_owned(), branch.trim().to_owned()))
}

/// Answers to the file's questions: the order's custom fields whose key is the question's name.
fn answers(service: &Service) -> BTreeMap<String, String> {
    service
        .custom_fields
        .as_object()
        .map(|fields| {
            fields
                .iter()
                .filter_map(|(key, value)| {
                    let value = match value {
                        Value::String(text) => text.clone(),
                        Value::Null => return None,
                        other => other.to_string(),
                    };
                    Some((key.clone(), value))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn server_id(server: &Server) -> laravel::Result<&str> {
    server
        .username
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| laravel::Error::msg("Enter the Aeflow server's id as this server's username."))
}

fn remote_id(service: &Service) -> laravel::Result<&str> {
    service
        .remote_id
        .as_deref()
        .ok_or_else(|| laravel::Error::msg("This service has no Aeflow application."))
}

fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

async fn call(server: &Server, method: &str, path: &str, body: Option<Value>) -> laravel::Result<Value> {
    send(server, method, path, body).await?.1
}

async fn send(
    server: &Server,
    method: &str,
    path: &str,
    body: Option<Value>,
) -> laravel::Result<(u16, laravel::Result<Value>)> {
    let scheme = if server.secure { "https" } else { "http" };
    let host = server
        .hostname
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_end_matches('/');
    let port = server.port.map(|port| format!(":{port}")).unwrap_or_default();
    let url = format!("{scheme}://{host}{port}/api/v1{path}");
    let token = server.plain_secret().unwrap_or_default();

    let request = match method {
        "POST" => client::post(&url),
        "DELETE" => client::delete(&url),
        _ => client::get(&url),
    };
    let request = request
        .header("Authorization", format!("Bearer {token}"))
        .header("Accept", "application/json")
        .timeout(std::time::Duration::from_secs(if method == "GET" { 10 } else { 60 }));
    let response = match body {
        Some(body) => request.json(body).await?,
        None => request.await?,
    };

    let status = response.status().as_u16();
    let parsed: Value = serde_json::from_str(&response.text()).unwrap_or(Value::Null);
    if (200..300).contains(&status) {
        return Ok((status, Ok(parsed)));
    }

    let reason = first_error(&parsed).unwrap_or_else(|| match status {
        401 => "the API token was refused".to_owned(),
        403 => "the API token can't make changes".to_owned(),
        404 => "not found".to_owned(),
        _ => format!("HTTP {status}"),
    });
    Ok((status, Err(laravel::Error::msg(format!("Aeflow: {reason}")))))
}

/// Aeflow answers a refused request with `message` and, for a form, `errors` by field.
fn first_error(body: &Value) -> Option<String> {
    body["errors"]
        .as_object()
        .and_then(|errors| errors.values().find_map(|messages| messages[0].as_str()))
        .or(body["message"].as_str())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_first_field_error() {
        let body =
            json!({ "message": "The given data was invalid.", "errors": { "domain": ["That domain is taken."] } });
        assert_eq!(first_error(&body).as_deref(), Some("That domain is taken."));
        assert_eq!(
            first_error(&json!({ "message": "Forbidden" })).as_deref(),
            Some("Forbidden")
        );
    }
}
