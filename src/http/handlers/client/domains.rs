use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use super::dashboard::DomainRow;
use crate::http::handlers::cart_items::is_hostname;
use crate::models::{Domain, User};
use crate::support::{i18n, keys};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let user_id = user.id as i64;
    let domains = db::query!(
        "SELECT id, uuid, name, status, kind, expiry_date, next_due_date, auto_renew, recurring_amount, billing_cycle FROM domains
         WHERE user_id = {user_id} ORDER BY status = 'active' DESC, name"
    )
    .select_as::<DomainRow>()
    .await?;

    Ok(inertia::render("Client/Domains/Index", props! { domains }))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::domain(key).await?;
    let domain = Domain::find_for_user(id, user.id as i64).await?.or_abort(404)?;
    let epp_code = (domain.status == "active")
        .then(|| {
            domain
                .epp_code
                .as_deref()
                .and_then(|code| laravel::crypt::decrypt_string(code).ok())
        })
        .flatten();
    let domain = domain.for_client()?;

    Ok(inertia::render("Client/Domains/Show", props! { domain, epp_code }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateDomain {
    #[validate(max_items(5))]
    pub nameservers: Vec<String>,
    pub auto_renew: bool,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(key): Params<Uuid>,
    Valid(input): Valid<UpdateDomain>,
) -> laravel::Result<Redirect> {
    let id = keys::domain(key).await?;
    let domain = Domain::find_for_user(id, user.id as i64).await?.or_abort(404)?;
    let nameservers: Vec<String> = input
        .nameservers
        .iter()
        .map(|ns| ns.trim().to_lowercase())
        .filter(|ns| !ns.is_empty())
        .collect();

    if nameservers.len() < 2 {
        invalid!(nameservers => i18n::t("Enter at least two nameservers."));
    }
    if nameservers.iter().any(|ns| !is_hostname(ns)) {
        invalid!(nameservers => i18n::t("Each nameserver must be a hostname, like ns1.example.com."));
    }

    let value = serde_json::to_value(&nameservers)?;

    db::query!(
        "UPDATE domains SET nameservers = {value}, auto_renew = {input.auto_renew}, updated_at = now() WHERE id = {domain.id}"
    )
    .update()
    .await?;

    inertia::flash(
        "success",
        i18n::t("Domain settings saved. Registrar changes may take a few hours to apply."),
    )?;

    Ok(Redirect::to(format!("/client/domains/{key}")))
}
