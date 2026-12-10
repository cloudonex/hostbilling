use laravel::db;
use laravel::time::civil::Date;
use laravel::time::{Dates, ToSpan};

use crate::actions::{activity, licenses};
use crate::jobs::{ProvisionService, ServiceAction};
use crate::mail::{self, Notice};
use crate::models::{Domain, Server, Service};
use crate::services::modules;
use crate::support::i18n;
use crate::support::{catalog, settings};

/// A paid service term: extend the due date, then set up a new service or lift an overdue suspension.
pub async fn service_paid(service_id: i64, period_end: Option<Date>) -> laravel::Result<()> {
    let Some(service) = Service::find(service_id).await? else {
        return Ok(());
    };

    if let Some(period_end) = period_end
        && service.next_due_date.is_none_or(|due| period_end > due)
    {
        db::query!("UPDATE services SET next_due_date = {period_end}, updated_at = now() WHERE id = {service_id}")
            .update()
            .await?;
    }

    match service.status.as_str() {
        "pending" => {
            let product = catalog::product(service.product_id).await?;

            if product
                .as_ref()
                .is_some_and(|product| product.auto_setup && modules::is_automated(&product.module))
            {
                ProvisionService { service_id }.dispatch().await?;
            } else if let Some(product) = product.filter(|product| product.delivery != "manual") {
                deliver(&service, &product).await?;
            } else {
                activity::log(
                    Some(service.user_id),
                    None,
                    "service.awaiting_setup",
                    &format!("Service #{service_id} is paid and waiting for manual setup"),
                )
                .await?;
            }
        }
        "suspended" if service.suspend_reason.as_deref() == Some(OVERDUE) => {
            ServiceAction {
                service_id,
                action: "unsuspend".into(),
                reason: None,
            }
            .dispatch()
            .await?;
        }
        _ => {}
    }

    Ok(())
}

pub const OVERDUE: &str = "Overdue payment";

/// Staff retry of automatic delivery, e.g. after topping up the licence key pool.
pub async fn deliver_now(service_id: i64) -> laravel::Result<()> {
    let service = Service::find(service_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("service missing"))?;
    let product = catalog::product(service.product_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("product missing"))?;
    if service.status != "pending" {
        return Err(laravel::Error::msg("only pending services can be delivered"));
    }
    if product.delivery == "license" && licenses::available(product.id).await? < i64::from(service.quantity) {
        return Err(laravel::Error::msg(
            "the licence key pool doesn't have enough keys; add more on the product first",
        ));
    }

    deliver(&service, &product).await
}

/// Hands over a paid general product without staff: instant delivery activates it, licence delivery
/// assigns keys from the pool first. An empty pool leaves the order pending for staff to fill.
async fn deliver(service: &Service, product: &catalog::Product) -> laravel::Result<()> {
    let mut license_key = None;

    if product.delivery == "license" {
        match licenses::assign(product.id, service.id, service.quantity).await? {
            Some(keys) => license_key = Some(keys.join("\n")),
            None => {
                activity::log(
                    Some(service.user_id),
                    None,
                    "service.awaiting_license",
                    &format!(
                        "Service #{} is paid but {} has no licence keys left",
                        service.id, product.name
                    ),
                )
                .await?;

                let settings = settings::get().await?;
                let locale = i18n::for_staff().await?;
                let notice = i18n::using(&locale, || {
                    Notice::new(i18n::t_with(
                        "Licence keys needed for :product",
                        &[("product", &product.name)],
                    ))
                    .line(i18n::t(
                        "An order was paid but the licence key pool is empty. Add keys, then activate the service.",
                    ))
                    .action(
                        i18n::t("Open service"),
                        mail::url(&format!("/admin/services/{}", service.uuid)),
                    )
                });
                return notice.send_to(&settings.company_email).await;
            }
        }
    }

    if let Some(keys) = &license_key {
        let encrypted = laravel::crypt::encrypt_string(keys)?;
        db::query!("UPDATE services SET license_key = {encrypted} WHERE id = {service.id}")
            .update()
            .await?;
    }

    activate(service.id, None, None, None, None, None, true).await
}

pub async fn domain_paid(domain_id: i64, period_end: Option<Date>) -> laravel::Result<()> {
    let Some(domain) = Domain::find(domain_id).await? else {
        return Ok(());
    };

    if domain.status == "active" {
        let extends_expiry = domain.billing_cycle == "annually";

        db::query!(
            "UPDATE domains SET
                next_due_date = GREATEST(COALESCE(next_due_date, {period_end}), {period_end}),
                expiry_date = CASE WHEN {extends_expiry} AND expiry_date IS NOT NULL
                    THEN (expiry_date + interval '1 year')::date ELSE expiry_date END,
                updated_at = now()
             WHERE id = {domain_id}"
        )
        .update()
        .await?;
    } else {
        activity::log(
            Some(domain.user_id),
            None,
            "domain.awaiting_registration",
            &format!("Domain {} is paid and waiting for registration", domain.name),
        )
        .await?;
    }

    Ok(())
}

/// Sets up a paid service through its product's module and emails the welcome message.
pub async fn provision(service_id: i64) -> laravel::Result<()> {
    let service = Service::find(service_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("service missing"))?;
    let product = catalog::product(service.product_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("product missing"))?;
    let server_id = service
        .server_id
        .or(product.server_id)
        .ok_or_else(|| laravel::Error::msg("No server is assigned to this product."))?;
    let server = Server::find(server_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("server missing"))?;
    let email: String = db::query!("SELECT email FROM users WHERE id = {service.user_id}")
        .scalar()
        .await?
        .unwrap_or_default();

    let account = modules::create(&product, &server, &service, &email).await?;
    if let Some(remote_id) = &account.remote_id {
        db::query!("UPDATE services SET remote_id = {remote_id} WHERE id = {service_id}")
            .update()
            .await?;
    }
    let access_details = (product.module == "aeflow")
        .then(|| service.domain.as_ref().map(|domain| format!("https://{domain}")))
        .flatten();

    activate(
        service_id,
        Some(server_id),
        account.username,
        account.password,
        account.ip,
        access_details,
        true,
    )
    .await
}

/// Marks a service active with its access details; used by modules and by staff accepting an order by hand.
pub async fn activate(
    service_id: i64,
    server_id: Option<i64>,
    username: Option<String>,
    password: Option<String>,
    dedicated_ip: Option<String>,
    access_details: Option<String>,
    send_welcome: bool,
) -> laravel::Result<()> {
    let encrypted = password.as_deref().map(laravel::crypt::encrypt_string).transpose()?;

    let service: Service = db::query!(
        "UPDATE services SET status = 'active',
            server_id = COALESCE({server_id}, server_id),
            username = COALESCE({username}, username),
            password = COALESCE({encrypted}, password),
            dedicated_ip = COALESCE({dedicated_ip}, dedicated_ip),
            access_details = COALESCE({access_details}, access_details),
            registration_date = COALESCE(registration_date, CURRENT_DATE),
            updated_at = now()
         WHERE id = {service_id} RETURNING *"
    )
    .update_returning_as()
    .await?
    .ok_or_else(|| laravel::abort(404))?;

    if let Some(order_id) = service.order_id {
        db::query!(
            "UPDATE orders SET status = 'active', updated_at = now()
             WHERE id = {order_id} AND status = 'pending'
               AND NOT EXISTS (SELECT 1 FROM services WHERE order_id = {order_id} AND status = 'pending')"
        )
        .update()
        .await?;
    }

    activity::log(
        Some(service.user_id),
        None,
        "service.activated",
        &format!("Service #{} activated", service.id),
    )
    .await?;

    if send_welcome {
        send_welcome_email(&service).await?;
    }

    Ok(())
}

pub async fn send_welcome_email(service: &Service) -> laravel::Result<()> {
    let settings = settings::get().await?;
    let product = catalog::product(service.product_id).await?;
    let server = match service.server_id {
        Some(id) => Server::find(id).await?,
        None => None,
    };
    let email: String = db::query!("SELECT email FROM users WHERE id = {service.user_id}")
        .scalar()
        .await?
        .unwrap_or_default();
    let locale = i18n::for_user(service.user_id).await?;
    let product = product.map(|mut product| {
        product.localize_to(&locale);
        product
    });
    let notice = i18n::using(&locale, || {
        welcome_notice(service, product.as_ref(), server.as_ref(), &settings)
    });

    notice.send_to(&email).await
}

fn welcome_notice(
    service: &Service,
    product: Option<&catalog::Product>,
    server: Option<&Server>,
    settings: &settings::Settings,
) -> Notice {
    let product_name = product.map_or_else(|| i18n::t("service"), |product| product.name.clone());

    let mut notice =
        Notice::new(i18n::t_with("Your :product is ready", &[("product", &product_name)])).line(i18n::t_with(
            "Your :product with :company has been set up and is ready to use.",
            &[("product", &product_name), ("company", &settings.company_name)],
        ));

    if let Some(intro) = product.and_then(|product| product.welcome_email.as_deref()) {
        notice = notice.markdown(intro);
    }
    if service.quantity > 1 {
        notice = notice.detail(i18n::t("Quantity"), service.quantity.to_string());
    }
    if let Some(keys) = service.plain_license_key() {
        for (index, key) in keys.lines().enumerate() {
            let label = if service.quantity > 1 {
                i18n::t_with("Licence key :number", &[("number", &(index + 1))])
            } else {
                i18n::t("Licence key")
            };
            notice = notice.detail(label, key);
        }
    }
    if let Some(product) = product {
        if let Some(note) = product.delivery_note.as_deref() {
            notice = notice.markdown(note);
        }
        if product.has_download() {
            notice = notice.line(i18n::t("Your download is available in the client area."));
        }
    }
    if let Some(domain) = &service.domain {
        notice = notice.detail(i18n::t("Domain"), domain);
    }
    if let Some(username) = &service.username {
        notice = notice.detail(i18n::t("Username"), username);
    }
    if let Some(password) = service.plain_password() {
        notice = notice.detail(i18n::t("Password"), password);
    }
    if let Some(ip) = service
        .dedicated_ip
        .as_ref()
        .or(server.and_then(|server| server.ip_address.as_ref()))
    {
        notice = notice.detail(i18n::t("Server IP"), ip);
    }
    if let Some(server) = server {
        if server.module == "cpanel" {
            notice = notice.detail(i18n::t("Control panel"), format!("https://{}:2083", server.hostname));
        }
        for (index, nameserver) in server.nameservers.iter().enumerate() {
            notice = notice.detail(
                i18n::t_with("Nameserver :number", &[("number", &(index + 1))]),
                nameserver,
            );
        }
    }
    if let Some(details) = service.access_details.as_ref().filter(|text| !text.trim().is_empty()) {
        notice = notice.line(details.clone());
    }

    notice.action(
        i18n::t("Open client area"),
        mail::url(&format!("/client/services/{}", service.uuid)),
    )
}

/// Runs a module action (suspend, unsuspend, terminate) and records the new status.
pub async fn run_action(service_id: i64, action: &str, reason: Option<&str>) -> laravel::Result<()> {
    let service = Service::find(service_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("service missing"))?;
    let product = catalog::product(service.product_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("product missing"))?;
    let server = match service.server_id {
        Some(id) => Server::find(id).await?,
        None => None,
    };

    if let Some(server) = server.as_ref().filter(|_| modules::is_automated(&product.module)) {
        match action {
            "suspend" => modules::suspend(&product.module, server, &service, reason.unwrap_or("Suspended")).await?,
            "unsuspend" => modules::unsuspend(&product.module, server, &service).await?,
            "terminate" => modules::terminate(&product.module, server, &service).await?,
            _ => {}
        }
    }

    let status = match action {
        "suspend" => "suspended",
        "unsuspend" => "active",
        "terminate" => "terminated",
        "cancel" => "cancelled",
        _ => return Ok(()),
    };
    let reason = if action == "suspend" { reason } else { None };

    db::query!(
        "UPDATE services SET status = {status}, suspend_reason = {reason}, updated_at = now() WHERE id = {service_id}"
    )
    .update()
    .await?;

    activity::log(
        Some(service.user_id),
        None,
        &format!("service.{action}"),
        &format!("Service #{service_id}: {action}"),
    )
    .await
}

pub fn first_due(today: Date, months: i32) -> Date {
    today.plus(months.months())
}
