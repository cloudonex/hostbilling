use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use super::Filters;
use super::dashboard::recent_orders;
use crate::actions::{activity, invoices};
use crate::jobs::ProvisionService;
use crate::models::{Domain, Order};
use crate::services::modules;
use crate::support::i18n;
use crate::support::{catalog, keys};

#[derive(Serialize, db::FromRow)]
struct OrderService {
    id: i64,
    uuid: Uuid,
    product: String,
    module: String,
    auto_setup: bool,
    domain: Option<String>,
    status: String,
    billing_cycle: String,
    first_amount: i64,
    recurring_amount: i64,
    #[db(json)]
    options: serde_json::Value,
    server_id: Option<i64>,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let status = filters.status.clone();
    let orders = recent_orders(status.as_deref(), Filters::PER_PAGE, filters.offset()).await?;
    let total: i64 = db::query!("SELECT COUNT(*) FROM orders WHERE ({status}::text IS NULL OR status = {status})")
        .scalar()
        .await?
        .unwrap_or(0);
    let meta = filters.meta(total);

    Ok(inertia::render("Admin/Orders/Index", props! { orders, meta }))
}

pub async fn show(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::order(key).await?;
    let order = db::query!("SELECT * FROM orders WHERE id = {id}")
        .select_one_as::<Order>()
        .await?
        .or_abort(404)?;
    let client = db::query!("SELECT id, uuid, name, email, company FROM users WHERE id = {order.user_id}")
        .select_one()
        .await?
        .or_abort(404)?;
    let client = serde_json::json!({
        "id": client.try_get::<i64>("id")?,
        "uuid": client.try_get::<Uuid>("uuid")?,
        "name": client.try_get::<String>("name")?,
        "email": client.try_get::<String>("email")?,
        "company": client.try_get::<Option<String>>("company")?,
    });
    let services = db::query!(
        "SELECT s.id, s.uuid, p.name AS product, p.module, p.auto_setup, s.domain, s.status, s.billing_cycle, s.first_amount,
            s.recurring_amount, s.options, COALESCE(s.server_id, p.server_id) AS server_id
         FROM services s JOIN products p ON p.id = s.product_id WHERE s.order_id = {id} ORDER BY s.id"
    )
    .select_as::<OrderService>()
    .await?;
    let domains = db::query!("SELECT * FROM domains WHERE order_id = {id} ORDER BY id")
        .select_as::<Domain>()
        .await?;
    let invoice = match order.invoice_id {
        Some(invoice_id) => invoices::find(invoice_id).await?,
        None => None,
    };
    let servers = super::servers::options().await?;

    Ok(inertia::render(
        "Admin/Orders/Show",
        props! { order, client, services, domains, invoice, servers },
    ))
}

/// Accepts a paid order: automated services are provisioned, domains are marked registered, the order goes active.
pub async fn accept(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::order(key).await?;
    let order = db::query!("SELECT * FROM orders WHERE id = {id}")
        .select_one_as::<Order>()
        .await?
        .or_abort(404)?;
    let services = db::query!("SELECT id, uuid, product_id FROM services WHERE order_id = {id} AND status = 'pending'")
        .select()
        .await?;
    let mut manual = 0;

    for row in services {
        let service_id: i64 = row.try_get("id")?;
        let product_id: i64 = row.try_get("product_id")?;
        let product = catalog::product(product_id).await?.or_abort(404)?;

        if modules::is_automated(&product.module) {
            ProvisionService { service_id }.dispatch().await?;
        } else {
            manual += 1;
        }
    }

    db::query!(
        "UPDATE domains SET status = 'active', registration_date = COALESCE(registration_date, CURRENT_DATE),
            expiry_date = COALESCE(expiry_date, (CURRENT_DATE + make_interval(years => years))::date), updated_at = now()
         WHERE order_id = {id} AND status = 'pending'"
    )
    .update()
    .await?;

    if manual == 0 {
        db::query!("UPDATE orders SET status = 'active', updated_at = now() WHERE id = {id}")
            .update()
            .await?;
    }

    activity::log(
        Some(order.user_id),
        None,
        "order.accepted",
        &format!("Order {} accepted", order.number),
    )
    .await?;
    inertia::flash(
        "success",
        if manual > 0 {
            i18n::t_with(
                "Order accepted. :count service(s) need their access details: activate them below.",
                &[("count", &manual)],
            )
        } else {
            i18n::t("Order accepted.")
        },
    )?;

    Ok(Redirect::to(format!("/admin/orders/{key}")))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Cancel {
    #[validate(required, one_of("cancelled", "fraud"))]
    pub status: String,
}

pub async fn cancel(Params(key): Params<Uuid>, Valid(input): Valid<Cancel>) -> laravel::Result<Redirect> {
    let id = keys::order(key).await?;
    let order = db::query!("SELECT * FROM orders WHERE id = {id}")
        .select_one_as::<Order>()
        .await?
        .or_abort(404)?;

    db::transaction(async |_| {
        db::query!("UPDATE orders SET status = {input.status}, updated_at = now() WHERE id = {id}").update().await?;
        db::query!("UPDATE services SET status = 'cancelled', updated_at = now() WHERE order_id = {id} AND status = 'pending'").update().await?;
        db::query!("UPDATE domains SET status = 'cancelled', updated_at = now() WHERE order_id = {id} AND status = 'pending'").update().await?;
        db::query!("UPDATE invoices SET status = 'cancelled', updated_at = now() WHERE id = {order.invoice_id} AND status = 'unpaid'").update().await?;
        db::query!("UPDATE affiliate_referrals SET status = 'rejected' WHERE order_id = {id} AND status = 'pending'").update().await?;

        Ok(())
    })
    .await?;

    activity::log(
        Some(order.user_id),
        None,
        "order.cancelled",
        &format!("Order {} marked {}", order.number, input.status),
    )
    .await?;

    Ok(Redirect::to(format!("/admin/orders/{key}")))
}
