use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use super::dashboard::{self, InvoiceRow};
use crate::actions::activity;
use crate::models::{Server, Service, User};
use crate::services::aeflow;
use crate::support::i18n;
use crate::support::{catalog, cycle, keys};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let services = dashboard::services(user.id as i64, None).await?;

    Ok(inertia::render("Client/Services/Index", props! { services }))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::service(key).await?;
    let service = Service::find_for_user(id, user.id as i64).await?.or_abort(404)?;
    let mut product = catalog::product(service.product_id).await?.or_abort(404)?;
    product.localize();
    let server = match service.server_id {
        Some(id) => Server::find(id).await?,
        None => None,
    };
    let invoices = db::query!(
        "SELECT DISTINCT i.id, i.uuid, i.number, i.status, i.issue_date, i.due_date, i.total, i.amount_paid
         FROM invoices i JOIN invoice_items ii ON ii.invoice_id = i.id
         WHERE ii.related_kind IN ('service', 'setup') AND ii.related_id = {id} AND i.user_id = {service.user_id}
         ORDER BY i.issue_date DESC"
    )
    .select_as::<InvoiceRow>()
    .await?;

    let hosting = product.is_hosting();
    let application = match server.as_ref().filter(|server| server.module == "aeflow") {
        Some(server) if service.status == "active" && service.remote_id.is_some() => {
            Some(application(server, &service).await)
        }
        _ => None,
    };
    let access = (service.status == "active").then(|| {
        if !hosting {
            return json!({
                "license_keys": service.plain_license_key().map(|keys| keys.lines().map(str::to_owned).collect::<Vec<_>>()).unwrap_or_default(),
                "download": product.has_download().then(|| format!("/client/services/{}/download", service.uuid)),
                "instructions": crate::support::markdown::to_html_option(product.delivery_note.as_deref()),
                "details": service.access_details,
            });
        }
        json!({
            "username": service.username,
            "password": service.plain_password(),
            "ip": service.dedicated_ip.clone().or(server.as_ref().and_then(|server| server.ip_address.clone())),
            "hostname": server.as_ref().filter(|server| server.module != "aeflow").map(|server| server.hostname.clone()),
            "panel_url": server.as_ref().filter(|server| server.module == "cpanel").map(|server| format!("https://{}:2083", server.hostname)),
            "nameservers": server.as_ref().map(|server| server.nameservers.clone()).unwrap_or_default(),
            "details": service.access_details,
            "application": application,
        })
    });
    let cycle_label = cycle::label(&service.billing_cycle);
    let recurring = cycle::is_recurring(&service.billing_cycle);
    let product =
        json!({ "name": product.name, "kind": product.kind, "features": product.features, "hosting": hosting });
    let service = service.for_client()?;

    Ok(inertia::render(
        "Client/Services/Show",
        props! { service, product, access, invoices, cycle_label, recurring },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Cancellation {
    #[validate(required, max_length(2000))]
    pub reason: String,
}

pub async fn cancel(
    Authenticated(user): Authenticated<User>,
    Params(key): Params<Uuid>,
    Valid(input): Valid<Cancellation>,
) -> laravel::Result<Redirect> {
    let id = keys::service(key).await?;
    let service = Service::find_for_user(id, user.id as i64).await?.or_abort(404)?;

    db::query!(
        "UPDATE services SET cancel_requested_at = now(), cancel_reason = {input.reason}, updated_at = now()
         WHERE id = {service.id} AND cancel_requested_at IS NULL"
    )
    .update()
    .await?;

    activity::log(
        Some(service.user_id),
        Some(user.id as i64),
        "service.cancel_requested",
        &format!("Cancellation requested for service #{}", service.id),
    )
    .await?;
    inertia::flash(
        "success",
        i18n::t("Cancellation requested. The service stays active until the end of the paid term."),
    )?;

    Ok(Redirect::to(format!("/client/services/{key}")))
}

/// The Aeflow application behind a service, as the client sees it: building, live or paused, and the link its
/// deploy.aeflow.json offers to finish setting it up, such as creating the first administrator.
async fn application(server: &Server, service: &Service) -> serde_json::Value {
    match aeflow::status(server, service).await {
        Ok(status) => {
            let state = if status.paused {
                "paused"
            } else if status.deployed {
                "live"
            } else if status.status == "failed" {
                "failed"
            } else {
                "deploying"
            };
            json!({
                "state": state,
                "welcome": status.welcome.filter(|_| status.deployed).map(|(label, url)| json!({ "label": label, "url": url })),
            })
        }
        Err(error) => {
            tracing::warn!(service = service.id, %error, "couldn't read the Aeflow application");
            json!({ "state": "unknown", "welcome": null })
        }
    }
}
