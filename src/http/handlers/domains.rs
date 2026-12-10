use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::stream::{self, StreamExt};
use serde::Serialize;

use crate::services::rdap::{self, Availability};
use crate::support::catalog;
use crate::support::i18n;

#[laravel::query]
pub struct Search {
    pub q: Option<String>,
}

#[derive(Serialize)]
pub struct Result {
    pub domain: String,
    pub tld: String,
    pub status: Availability,
    pub register_price: i64,
    pub transfer_price: i64,
    pub renew_price: i64,
    pub exact: bool,
}

pub async fn index(Query(search): Query<Search>) -> laravel::Result<Page> {
    let tlds = catalog::tlds().await?;
    let query = search.q.as_deref().map(catalog::normalize_domain).unwrap_or_default();
    let mut results = Vec::new();
    let mut error = None;

    if !query.is_empty() {
        let (label, exact_tld) = match catalog::split_domain(&query, &tlds) {
            Some((label, tld)) => (label.to_owned(), Some(tld.tld.clone())),
            None => (query.split('.').next().unwrap_or_default().to_owned(), None),
        };

        if catalog::is_valid_label(&label) {
            let mut candidates: Vec<catalog::Tld> = Vec::new();
            if let Some(exact) = &exact_tld {
                candidates.extend(tlds.iter().filter(|tld| &tld.tld == exact).cloned());
            }
            candidates.extend(
                tlds.iter()
                    .filter(|tld| Some(&tld.tld) != exact_tld.as_ref())
                    .take(7)
                    .cloned(),
            );

            let lookups: Vec<(String, catalog::Tld, bool)> = candidates
                .into_iter()
                .map(|tld| {
                    (
                        format!("{label}{}", tld.tld),
                        tld.clone(),
                        Some(&tld.tld) == exact_tld.as_ref(),
                    )
                })
                .collect();

            results = stream::iter(lookups)
                .map(|(domain, tld, exact)| async move {
                    Result {
                        status: rdap::check(&domain).await,
                        domain,
                        tld: tld.tld,
                        register_price: tld.register_price,
                        transfer_price: tld.transfer_price,
                        renew_price: tld.renew_price,
                        exact,
                    }
                })
                .buffered(8)
                .collect()
                .await;
        } else {
            error = Some(i18n::t("Enter a domain name using letters, numbers and hyphens."));
        }
    }

    Ok(inertia::render(
        "Domains/Search",
        props! { query, results, error, tlds },
    ))
}
