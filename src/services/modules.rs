//! Provisioning modules. `manual` means staff set the account up and enter the access details by hand.

use serde::Serialize;

use crate::models::{Server, Service};
use crate::services::{aeflow, cpanel};
use crate::support::catalog::Product;
use crate::support::i18n::{self, tk};

#[derive(Clone, Debug, Serialize)]
pub struct ModuleInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub available: bool,
}

pub const MODULES: [ModuleInfo; 7] = [
    ModuleInfo {
        id: "manual",
        name: tk("Manual provisioning"),
        kind: "any",
        available: true,
    },
    ModuleInfo {
        id: "cpanel",
        name: "cPanel / WHM",
        kind: "shared",
        available: true,
    },
    ModuleInfo {
        id: "aeflow",
        name: "Aeflow",
        kind: "any",
        available: true,
    },
    ModuleInfo {
        id: "directadmin",
        name: "DirectAdmin",
        kind: "shared",
        available: false,
    },
    ModuleInfo {
        id: "plesk",
        name: "Plesk",
        kind: "shared",
        available: false,
    },
    ModuleInfo {
        id: "virtualizor",
        name: "Virtualizor",
        kind: "vps",
        available: false,
    },
    ModuleInfo {
        id: "proxmox",
        name: "Proxmox VE",
        kind: "vps",
        available: false,
    },
];

/// Every module, with its name in the current language, for the admin's forms.
pub fn list() -> Vec<serde_json::Value> {
    MODULES
        .iter()
        .map(|info| {
            serde_json::json!({
                "id": info.id,
                "name": i18n::t(info.name),
                "kind": info.kind,
                "available": info.available,
            })
        })
        .collect()
}

pub struct Account {
    pub username: Option<String>,
    pub password: Option<String>,
    pub ip: Option<String>,
    /// The account's id in the module's own system, for later calls.
    pub remote_id: Option<String>,
}

pub fn is_automated(module: &str) -> bool {
    MODULES
        .iter()
        .any(|info| info.id == module && info.available && module != "manual")
}

pub async fn create(product: &Product, server: &Server, service: &Service, email: &str) -> laravel::Result<Account> {
    match product.module.as_str() {
        "cpanel" => cpanel::create(server, service, product, email).await,
        "aeflow" => aeflow::create(server, service, product).await,
        other => Err(laravel::Error::msg(format!(
            "Module `{other}` cannot create accounts yet."
        ))),
    }
}

pub async fn suspend(module: &str, server: &Server, service: &Service, reason: &str) -> laravel::Result<()> {
    match module {
        "cpanel" => cpanel::suspend(server, service, reason).await,
        "aeflow" => aeflow::suspend(server, service).await,
        _ => Ok(()),
    }
}

pub async fn unsuspend(module: &str, server: &Server, service: &Service) -> laravel::Result<()> {
    match module {
        "cpanel" => cpanel::unsuspend(server, service).await,
        "aeflow" => aeflow::unsuspend(server, service).await,
        _ => Ok(()),
    }
}

pub async fn terminate(module: &str, server: &Server, service: &Service) -> laravel::Result<()> {
    match module {
        "cpanel" => cpanel::terminate(server, service).await,
        "aeflow" => aeflow::terminate(server, service).await,
        _ => Ok(()),
    }
}

pub async fn test_connection(server: &Server) -> laravel::Result<String> {
    match server.module.as_str() {
        "cpanel" => cpanel::test(server).await,
        "aeflow" => aeflow::test(server).await,
        "manual" => Ok(i18n::t("Manual servers need no connection.")),
        other => Err(laravel::Error::msg(i18n::t_with(
            "Module `:module` is not available yet.",
            &[("module", &other)],
        ))),
    }
}
