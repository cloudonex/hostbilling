//! The audit log: every change staff make, in the admin area or while signed in as a client, with who made it,
//! from where, and what it was about. The `audit_changes` middleware writes it for each request that changes
//! something; handlers may add a detail the path doesn't show with [`detail`].
//!
//! Request bodies are never stored: they carry passwords, API keys and card details.

use laravel::db;
use laravel::session::Session;
use laravel::str::Uuid;

use crate::models::User;
use crate::support::i18n::tk;

/// Put on every response made for an error, such as a form refused by validation: nothing changed.
#[derive(Clone, Copy)]
pub struct Refused;

/// The session key a handler leaves a detail under for the entry its request makes.
const DETAIL: &str = "audit_detail";

/// One change, ready to record.
pub struct Entry<'a> {
    pub actor: &'a User,
    /// The client whose account it happened in, when staff were signed in as them.
    pub client: Option<&'a User>,
    pub action: &'static str,
    pub description: &'static str,
    pub subject: Option<String>,
    pub detail: Option<String>,
    pub method: &'a str,
    pub path: &'a str,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
}

pub async fn record(entry: Entry<'_>) -> laravel::Result<()> {
    let actor_id = entry.actor.id as i64;
    let client_id = entry.client.map(|client| client.id as i64);
    let client_name = entry.client.map(|client| client.name.clone());
    let user_agent = entry
        .user_agent
        .map(|agent| agent.chars().take(500).collect::<String>());
    let detail = entry.detail.map(|detail| detail.chars().take(500).collect::<String>());
    let subject = entry
        .subject
        .map(|subject| subject.chars().take(255).collect::<String>());
    let path: String = entry.path.chars().take(500).collect();

    db::query!(
        "INSERT INTO audit_logs (actor_id, actor_name, actor_email, client_id, client_name, action, description,
            subject, detail, method, path, ip, user_agent)
         VALUES ({actor_id}, {entry.actor.name}, {entry.actor.email}, {client_id}, {client_name}, {entry.action},
            {entry.description}, {subject}, {detail}, {entry.method}, {path}, {entry.ip}, {user_agent})"
    )
    .insert()
    .await?;

    Ok(())
}

/// Adds a detail to the entry the current request will make, such as which command was run.
pub fn detail(session: &Session, text: impl Into<String>) {
    session.put(DETAIL, text.into());
}

pub fn take_detail(session: &Session) -> Option<String> {
    session.pull::<String>(DETAIL)
}

/// The path with its ids replaced by `{id}`, as the routes are written.
pub fn pattern(path: &str) -> String {
    path.split('/')
        .map(|part| {
            if !part.is_empty()
                && (part.bytes().all(|byte| byte.is_ascii_digit())
                    || part.len() == 36 && part.matches('-').count() == 4)
            {
                "{id}"
            } else {
                part
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// What a change is called, by method and route. A change with no line here is still recorded, as
/// `other` with its path, so nothing escapes the log; `tests/audit.rs` checks every route has a line.
pub fn describe(method: &str, path: &str) -> (&'static str, &'static str) {
    match (method, pattern(path).as_str()) {
        ("POST", "/login") | ("POST", "/admin/login") => ("auth.login", tk("Signed in")),
        ("POST", "/logout") => ("auth.logout", tk("Signed out")),
        ("PUT", "/locale") => ("account.language", tk("Changed language")),
        ("DELETE", "/impersonation") => ("client.impersonation_ended", tk("Returned to own account")),

        ("POST", "/admin/billing-run") => ("billing.run", tk("Ran billing")),
        ("POST", "/admin/clients") => ("client.created", tk("Created a client")),
        ("PUT", "/admin/clients/{id}") => ("client.updated", tk("Updated a client")),
        ("POST", "/admin/clients/{id}/credit") => ("client.credit_adjusted", tk("Adjusted a client's credit")),
        ("POST", "/admin/clients/{id}/impersonation") => ("client.impersonated", tk("Signed in as a client")),
        ("POST", "/admin/orders/{id}/acceptance") => ("order.accepted", tk("Accepted an order")),
        ("POST", "/admin/orders/{id}/cancellation") => ("order.cancelled", tk("Cancelled an order")),
        ("PUT", "/admin/services/{id}") => ("service.updated", tk("Updated a service")),
        ("POST", "/admin/services/{id}/activation") => ("service.activated", tk("Activated a service")),
        ("POST", "/admin/services/{id}/commands") => ("service.command", tk("Ran a service command")),
        ("POST", "/admin/domains") => ("domain.created", tk("Added a domain")),
        ("PUT", "/admin/domains/{id}") => ("domain.updated", tk("Updated a domain")),
        ("POST", "/admin/invoices") => ("invoice.created", tk("Created an invoice")),
        ("PUT", "/admin/invoices/{id}") => ("invoice.updated", tk("Updated an invoice")),
        ("POST", "/admin/invoices/{id}/payments") => ("invoice.payment_recorded", tk("Recorded a payment")),
        ("POST", "/admin/invoices/{id}/reminder") => ("invoice.reminder_sent", tk("Sent an invoice reminder")),
        ("POST", "/admin/quotes") => ("quote.created", tk("Created a quote")),
        ("PUT", "/admin/quotes/{id}") => ("quote.updated", tk("Updated a quote")),
        ("DELETE", "/admin/quotes/{id}") => ("quote.deleted", tk("Deleted a quote")),
        ("POST", "/admin/quotes/{id}/delivery") => ("quote.sent", tk("Sent a quote")),
        ("POST", "/admin/quotes/{id}/invoice") => ("quote.invoiced", tk("Turned a quote into an invoice")),
        ("POST", "/admin/groups") => ("product_group.created", tk("Created a product group")),
        ("PUT", "/admin/groups/{id}") => ("product_group.updated", tk("Updated a product group")),
        ("DELETE", "/admin/groups/{id}") => ("product_group.deleted", tk("Deleted a product group")),
        ("POST", "/admin/products") => ("product.created", tk("Created a product")),
        ("PUT", "/admin/products/{id}") => ("product.updated", tk("Updated a product")),
        ("DELETE", "/admin/products/{id}") => ("product.deleted", tk("Deleted a product")),
        ("POST", "/admin/tlds") => ("tld.saved", tk("Saved domain pricing")),
        ("DELETE", "/admin/tlds/{id}") => ("tld.deleted", tk("Deleted domain pricing")),
        ("POST", "/admin/coupons") => ("coupon.created", tk("Created a coupon")),
        ("DELETE", "/admin/coupons/{id}") => ("coupon.deleted", tk("Deleted a coupon")),
        ("PUT", "/admin/affiliates/{id}") => ("affiliate.updated", tk("Updated an affiliate")),
        ("POST", "/admin/affiliates/{id}/payouts") => ("affiliate.paid", tk("Recorded an affiliate payout")),
        ("POST", "/admin/pages") => ("page.created", tk("Created a page")),
        ("PUT", "/admin/pages/{id}") => ("page.updated", tk("Updated a page")),
        ("DELETE", "/admin/pages/{id}") => ("page.deleted", tk("Deleted a page")),
        ("POST", "/admin/announcements") => ("announcement.created", tk("Created an announcement")),
        ("PUT", "/admin/announcements/{id}") => ("announcement.updated", tk("Updated an announcement")),
        ("DELETE", "/admin/announcements/{id}") => ("announcement.deleted", tk("Deleted an announcement")),
        ("POST", "/admin/media") => ("media.uploaded", tk("Uploaded media")),
        ("PUT", "/admin/media/{id}") => ("media.updated", tk("Updated media")),
        ("DELETE", "/admin/media/{id}") => ("media.deleted", tk("Deleted media")),
        ("PUT", "/admin/menus") => ("menus.updated", tk("Updated the menus")),
        ("POST", "/admin/branding") => ("branding.updated", tk("Updated branding")),
        ("POST", "/admin/servers") => ("server.created", tk("Added a server")),
        ("PUT", "/admin/servers/{id}") => ("server.updated", tk("Updated a server")),
        ("DELETE", "/admin/servers/{id}") => ("server.deleted", tk("Deleted a server")),
        ("POST", "/admin/servers/{id}/test") => ("server.tested", tk("Tested a server connection")),
        ("PUT", "/admin/settings") => ("settings.updated", tk("Updated settings")),
        ("PUT", "/admin/settings/localisation") => ("settings.languages_updated", tk("Updated language settings")),
        ("PUT", "/admin/settings/tax") => ("settings.tax_updated", tk("Updated tax settings")),
        ("PUT", "/admin/settings/custom-code") => ("settings.custom_code", tk("Changed the custom code")),
        ("PUT", "/admin/settings/features") => ("settings.features", tk("Changed which features are on")),
        ("POST", "/admin/tickets") => ("ticket.opened", tk("Opened a ticket for a client")),
        ("PUT", "/admin/tickets/{id}") => ("ticket.updated", tk("Updated a ticket")),
        ("DELETE", "/admin/tickets/{id}") => ("ticket.deleted", tk("Deleted a ticket")),
        ("POST", "/admin/tickets/{id}/replies") => ("ticket.replied", tk("Replied to a ticket")),
        ("POST", "/admin/ticket-departments") => ("department.created", tk("Added a support department")),
        ("PUT", "/admin/ticket-departments/{id}") => ("department.updated", tk("Updated a support department")),
        ("DELETE", "/admin/ticket-departments/{id}") => ("department.deleted", tk("Deleted a support department")),
        ("PUT", "/admin/support-settings") => ("settings.support_updated", tk("Updated support settings")),
        ("POST", "/admin/canned-replies") => ("canned_reply.created", tk("Added a canned reply")),
        ("PUT", "/admin/canned-replies/{id}") => ("canned_reply.updated", tk("Updated a canned reply")),
        ("DELETE", "/admin/canned-replies/{id}") => ("canned_reply.deleted", tk("Deleted a canned reply")),
        ("POST", "/admin/help-articles") => ("help_article.created", tk("Added a help article")),
        ("PUT", "/admin/help-articles/{id}") => ("help_article.updated", tk("Updated a help article")),
        ("DELETE", "/admin/help-articles/{id}") => ("help_article.deleted", tk("Deleted a help article")),
        ("POST", "/admin/help-categories") => ("help_category.created", tk("Added a help centre category")),
        ("PUT", "/admin/help-categories/{id}") => ("help_category.updated", tk("Updated a help centre category")),
        ("DELETE", "/admin/help-categories/{id}") => ("help_category.deleted", tk("Deleted a help centre category")),
        ("POST", "/admin/help-sections") => ("help_section.created", tk("Added a help centre section")),
        ("PUT", "/admin/help-sections/{id}") => ("help_section.updated", tk("Updated a help centre section")),
        ("DELETE", "/admin/help-sections/{id}") => ("help_section.deleted", tk("Deleted a help centre section")),
        ("POST", "/admin/staff") => ("staff.created", tk("Added a member of staff")),
        ("PUT", "/admin/staff/{id}") => ("staff.updated", tk("Updated a member of staff")),
        ("POST", "/admin/roles") => ("role.created", tk("Created a role")),
        ("PUT", "/admin/roles/{id}") => ("role.updated", tk("Updated a role")),
        ("DELETE", "/admin/roles/{id}") => ("role.deleted", tk("Deleted a role")),

        // In the client area or the store, while signed in as a client.
        ("POST", "/client/services/{id}/cancellation") => {
            ("client.service_cancellation", tk("Requested a cancellation"))
        }
        ("PUT", "/client/domains/{id}") => ("client.domain_updated", tk("Updated a domain")),
        ("POST", "/client/invoices/{id}/credit") => ("client.credit_applied", tk("Paid an invoice with credit")),
        ("POST", "/client/credit") => ("client.credit_added", tk("Added funds")),
        ("POST", "/client/quotes/{id}/response") => ("client.quote_answered", tk("Answered a quote")),
        ("POST", "/client/tickets") => ("client.ticket_opened", tk("Opened a ticket")),
        ("POST", "/client/tickets/{id}/replies") => ("client.ticket_replied", tk("Replied to a ticket as the client")),
        ("POST", "/client/tickets/{id}/closure") => ("client.ticket_closed", tk("Closed a ticket")),
        ("POST", "/client/tickets/{id}/rating") => ("client.ticket_rated", tk("Rated a ticket")),
        ("POST", "/client/affiliate") => ("client.affiliate_joined", tk("Joined the affiliate program")),
        ("POST", "/client/affiliate/withdrawal") => {
            ("client.affiliate_withdrawal", tk("Asked for an affiliate withdrawal"))
        }
        ("PUT", "/admin/profile") => ("staff.profile_updated", tk("Updated their own profile")),
        ("PUT", "/admin/profile/password") => ("staff.password_changed", tk("Changed their own password")),
        ("PUT", "/client/account") => ("client.profile_updated", tk("Updated the profile")),
        ("PUT", "/client/account/password") => ("client.password_changed", tk("Changed the password")),
        ("POST", "/cart/domains") => ("cart.domain_added", tk("Added a domain to the cart")),
        ("PUT", "/cart/{id}/items/{id}") => ("cart.item_updated", tk("Changed the cart")),
        ("DELETE", "/cart/{id}/items/{id}") => ("cart.item_removed", tk("Changed the cart")),
        ("POST", "/cart/{id}/coupon") => ("cart.coupon_applied", tk("Applied a coupon")),
        ("DELETE", "/cart/{id}/coupon") => ("cart.coupon_removed", tk("Removed a coupon")),
        ("POST", "/cart/{id}/checkout") => ("cart.checkout", tk("Placed an order")),
        ("POST", "/help/articles/{id}/votes") => ("help.voted", tk("Rated a help article")),

        _ => ("other", tk("Made a change")),
    }
}

/// The record a path is about, by name, read before the request runs so a deleted one is still named.
pub async fn subject(path: &str) -> laravel::Result<Option<String>> {
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    let Some((index, key)) = parts
        .iter()
        .enumerate()
        .find_map(|(index, part)| part.parse::<Uuid>().ok().map(|key| (index, key)))
    else {
        return Ok(None);
    };
    let Some(kind) = index.checked_sub(1).map(|before| parts[before]) else {
        return Ok(None);
    };

    let name: Option<String> = match kind {
        "clients" => db::query!("SELECT name FROM users WHERE uuid = {key}").scalar().await?,
        "orders" => {
            db::query!("SELECT number FROM orders WHERE uuid = {key}")
                .scalar()
                .await?
        }
        "invoices" => {
            db::query!("SELECT number FROM invoices WHERE uuid = {key}")
                .scalar()
                .await?
        }
        "quotes" => {
            db::query!("SELECT number FROM quotes WHERE uuid = {key}")
                .scalar()
                .await?
        }
        "services" => {
            db::query!(
                "SELECT p.name || COALESCE(' (' || s.domain || ')', '') FROM services s
             JOIN products p ON p.id = s.product_id WHERE s.uuid = {key}"
            )
            .scalar()
            .await?
        }
        "domains" => {
            db::query!("SELECT name FROM domains WHERE uuid = {key}")
                .scalar()
                .await?
        }
        "products" => {
            db::query!("SELECT name FROM products WHERE uuid = {key}")
                .scalar()
                .await?
        }
        "groups" => {
            db::query!("SELECT name FROM product_groups WHERE uuid = {key}")
                .scalar()
                .await?
        }
        "pages" => {
            db::query!("SELECT title FROM pages WHERE uuid = {key}")
                .scalar()
                .await?
        }
        "announcements" => {
            db::query!("SELECT title FROM announcements WHERE uuid = {key}")
                .scalar()
                .await?
        }
        "coupons" => {
            db::query!("SELECT code FROM coupons WHERE uuid = {key}")
                .scalar()
                .await?
        }
        "tlds" => db::query!("SELECT tld FROM tlds WHERE uuid = {key}").scalar().await?,
        "media" => db::query!("SELECT name FROM media WHERE uuid = {key}").scalar().await?,
        "servers" => {
            db::query!("SELECT name FROM servers WHERE uuid = {key}")
                .scalar()
                .await?
        }
        "affiliates" => {
            db::query!("SELECT u.name FROM affiliates a JOIN users u ON u.id = a.user_id WHERE a.uuid = {key}")
                .scalar()
                .await?
        }
        _ => None,
    };

    Ok(name)
}
