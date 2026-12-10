use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::Server;
use crate::services::modules;
use crate::support::{i18n, keys};

#[derive(Serialize, db::FromRow)]
pub struct ServerOption {
    pub id: i64,
    pub name: String,
    pub module: String,
    pub hostname: String,
}

pub async fn options() -> laravel::Result<Vec<ServerOption>> {
    db::query!("SELECT id, uuid, name, module, hostname FROM servers WHERE active ORDER BY name")
        .select_as()
        .await
}

pub async fn index() -> laravel::Result<Page> {
    let servers = db::query!("SELECT * FROM servers ORDER BY name")
        .select_as::<Server>()
        .await?;
    let counts = db::query!("SELECT server_id, COUNT(*) AS accounts FROM services WHERE status IN ('active', 'suspended') AND server_id IS NOT NULL GROUP BY server_id")
        .select()
        .await?
        .into_iter()
        .map(|row| Ok((row.try_get::<i64>("server_id")?, row.try_get::<i64>("accounts")?)))
        .collect::<laravel::Result<std::collections::HashMap<i64, i64>>>()?;
    let modules = modules::list();

    Ok(inertia::render("Admin/Servers", props! { servers, counts, modules }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ServerForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(40))]
    pub module: String,
    #[validate(required, max_length(255))]
    pub hostname: String,
    #[validate(max_length(64))]
    pub ip_address: Option<String>,
    #[validate(max_length(255))]
    pub username: Option<String>,
    pub secret: Option<String>,
    pub port: Option<i32>,
    pub secure: bool,
    pub max_accounts: Option<i32>,
    pub nameservers: Vec<Option<String>>,
    pub active: bool,
}

pub async fn store(Valid(form): Valid<ServerForm>) -> laravel::Result<Redirect> {
    let secret = form.secret.as_deref().map(laravel::crypt::encrypt_string).transpose()?;
    let nameservers = clean_nameservers(&form.nameservers)?;

    db::query!(
        "INSERT INTO servers (name, module, hostname, ip_address, username, secret, port, secure, max_accounts, nameservers, active)
         VALUES ({form.name}, {form.module}, {form.hostname}, {form.ip_address}, {form.username}, {secret}, {form.port},
            {form.secure}, {form.max_accounts}, {nameservers}, {form.active})"
    )
    .insert()
    .await?;

    Ok(Redirect::to("/admin/servers"))
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<ServerForm>) -> laravel::Result<Redirect> {
    let id = keys::server(key).await?;
    let secret = form.secret.as_deref().map(laravel::crypt::encrypt_string).transpose()?;
    let nameservers = clean_nameservers(&form.nameservers)?;

    db::query!(
        "UPDATE servers SET name = {form.name}, module = {form.module}, hostname = {form.hostname},
            ip_address = {form.ip_address}, username = {form.username}, secret = COALESCE({secret}, secret),
            port = {form.port}, secure = {form.secure}, max_accounts = {form.max_accounts}, nameservers = {nameservers},
            active = {form.active}, updated_at = now()
         WHERE id = {id}"
    )
    .update()
    .await?;

    Ok(Redirect::to("/admin/servers"))
}

pub async fn destroy(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::server(key).await?;
    db::query!("DELETE FROM servers WHERE id = {id}").delete().await?;

    Ok(Redirect::to("/admin/servers"))
}

pub async fn test(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::server(key).await?;
    let server = Server::find(id).await?.or_abort(404)?;

    match modules::test_connection(&server).await {
        Ok(message) => inertia::flash("success", message)?,
        Err(error) => inertia::flash("error", i18n::t_with("Connection failed: :error", &[("error", &error)]))?,
    }

    Ok(Redirect::to("/admin/servers"))
}

fn clean_nameservers(nameservers: &[Option<String>]) -> laravel::Result<serde_json::Value> {
    let cleaned: Vec<String> = nameservers
        .iter()
        .flatten()
        .map(|ns| ns.trim().to_lowercase())
        .filter(|ns| !ns.is_empty())
        .collect();

    Ok(serde_json::to_value(cleaned)?)
}
