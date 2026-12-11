//! What staff may do. Each role grants permissions; the Administrator role grants all of them, and is the only
//! one that manages staff and roles, so nobody can give themselves more than they were given.

use laravel::db;
use serde::Serialize;

use crate::models::User;
use crate::support::i18n::tk;

/// Every permission, grouped as the role form shows them.
pub const GROUPS: &[(&str, &[(&str, &str)])] = &[
    (
        tk("Customers"),
        &[
            ("clients.view", tk("See clients")),
            ("clients.manage", tk("Add and edit clients, and adjust their credit")),
            ("clients.impersonate", tk("Sign in as a client")),
            ("orders.view", tk("See orders")),
            ("orders.manage", tk("Accept and cancel orders")),
            ("services.view", tk("See services")),
            ("services.manage", tk("Edit services and run module commands")),
            ("domains.view", tk("See domains")),
            ("domains.manage", tk("Add and edit domains")),
        ],
    ),
    (
        tk("Billing"),
        &[
            ("invoices.view", tk("See invoices and payments")),
            (
                "invoices.manage",
                tk("Create and edit invoices, record payments and run billing"),
            ),
            ("quotes.view", tk("See quotes")),
            ("quotes.manage", tk("Create, send and convert quotes")),
            ("affiliates.manage", tk("Manage affiliates and their payouts")),
        ],
    ),
    (
        tk("Support"),
        &[
            ("tickets.view", tk("See support tickets")),
            ("tickets.manage", tk("Answer, assign and close tickets")),
            (
                "support.manage",
                tk("Manage departments, canned replies and support settings"),
            ),
            ("help.manage", tk("Write help centre articles")),
        ],
    ),
    (
        tk("Store and website"),
        &[
            ("catalog.manage", tk("Manage products, domain pricing and coupons")),
            (
                "website.manage",
                tk("Manage pages, menus, announcements, media and branding"),
            ),
        ],
    ),
    (
        tk("System"),
        &[
            ("servers.manage", tk("Manage servers and modules")),
            ("settings.manage", tk("Change settings, tax and languages")),
            ("audit.view", tk("See the audit log")),
        ],
    ),
];

/// The Administrator role, which every installation has.
pub async fn administrator_role() -> laravel::Result<i64> {
    db::query!("SELECT id FROM roles WHERE administrator ORDER BY id LIMIT 1")
        .scalar()
        .await?
        .ok_or_else(|| laravel::Error::msg("the Administrator role is missing"))
}

pub fn exists(permission: &str) -> bool {
    GROUPS
        .iter()
        .any(|(_, permissions)| permissions.iter().any(|(key, _)| *key == permission))
}

/// What one member of staff may do.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Access {
    pub administrator: bool,
    pub permissions: Vec<String>,
}

impl Access {
    pub async fn of(user: &User) -> laravel::Result<Self> {
        if !user.is_admin() || user.status != "active" {
            return Ok(Self::default());
        }
        let Some(role_id) = user.staff_role_id else {
            return Ok(Self::default());
        };
        let role: Option<(bool, serde_json::Value)> =
            db::query!("SELECT administrator, permissions FROM roles WHERE id = {role_id}")
                .select_one_as()
                .await?;

        Ok(match role {
            Some((true, _)) => Self {
                administrator: true,
                permissions: Vec::new(),
            },
            Some((false, permissions)) => Self {
                administrator: false,
                permissions: serde_json::from_value(permissions).unwrap_or_default(),
            },
            None => Self::default(),
        })
    }

    pub fn can(&self, permission: &str) -> bool {
        self.administrator || self.permissions.iter().any(|granted| granted == permission)
    }

    /// May open a page or make a change, by its method and path under `/admin`.
    pub fn allows(&self, method: &str, path: &str) -> bool {
        match required(method, path) {
            Needs::Staff => true,
            Needs::Administrator => self.administrator,
            Needs::Any(permissions) => permissions.iter().any(|permission| self.can(permission)),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Needs {
    /// Anyone on the staff: the dashboard.
    Staff,
    /// Staff and roles, which only administrators manage.
    Administrator,
    /// One of these permissions.
    Any(&'static [&'static str]),
}

/// What a page or change under `/admin` needs. Anything not listed needs an administrator, so a new route is
/// closed until it is given a line here; `tests/staff.rs` checks every route has one.
pub fn required(method: &str, path: &str) -> Needs {
    let path = crate::support::audit::pattern(path);
    let path = path.strip_prefix("/admin").unwrap_or(&path);
    let reading = method == "GET" || method == "HEAD";
    let first = path.trim_start_matches('/').split('/').next().unwrap_or_default();
    let either = |view: &'static [&'static str], manage: &'static [&'static str]| {
        Needs::Any(if reading { view } else { manage })
    };

    match first {
        "" => Needs::Staff,
        // Each kind of result is filtered by the searcher's own permissions.
        "search" => Needs::Staff,
        // Everyone on the team keeps their own profile.
        "profile" => Needs::Staff,
        "clients" if path.ends_with("/impersonation") => Needs::Any(&["clients.impersonate"]),
        "clients" if path.ends_with("/create") || path.ends_with("/edit") => Needs::Any(&["clients.manage"]),
        "clients" => either(&["clients.view"], &["clients.manage"]),
        "orders" => either(&["orders.view"], &["orders.manage"]),
        "services" => either(&["services.view"], &["services.manage"]),
        "domains" if path.ends_with("/create") => Needs::Any(&["domains.manage"]),
        "domains" => either(&["domains.view"], &["domains.manage"]),
        "invoices" if path.ends_with("/create") => Needs::Any(&["invoices.manage"]),
        "invoices" | "payments" => either(&["invoices.view"], &["invoices.manage"]),
        "billing-run" => Needs::Any(&["invoices.manage"]),
        "quotes" if path.ends_with("/create") => Needs::Any(&["quotes.manage"]),
        "quotes" => either(&["quotes.view"], &["quotes.manage"]),
        "affiliates" => Needs::Any(&["affiliates.manage"]),
        "tickets" if path.ends_with("/create") => Needs::Any(&["tickets.manage"]),
        "tickets" => either(&["tickets.view"], &["tickets.manage"]),
        "ticket-departments" | "canned-replies" | "support-settings" => Needs::Any(&["support.manage"]),
        "help-articles" | "help-categories" | "help-sections" => Needs::Any(&["help.manage"]),
        // Article writers can add pictures.
        "media" if method == "POST" && path == "/media" => Needs::Any(&["website.manage", "help.manage"]),
        "products" | "groups" | "tlds" | "coupons" => Needs::Any(&["catalog.manage"]),
        "pages" | "announcements" | "media" | "menus" | "branding" | "content" => Needs::Any(&["website.manage"]),
        // Pickers for images in products, pages and branding.
        "media-library" => Needs::Any(&["website.manage", "catalog.manage", "settings.manage", "help.manage"]),
        "servers" => Needs::Any(&["servers.manage"]),
        // Custom code runs in every visitor's browser, so only administrators may change it.
        "settings" if path.starts_with("/settings/custom-code") => Needs::Administrator,
        "settings" => Needs::Any(&["settings.manage"]),
        "audit-log" => Needs::Any(&["audit.view"]),
        _ => Needs::Administrator,
    }
}
