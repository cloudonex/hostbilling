use std::collections::BTreeMap;

use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::cart::{self, CartItem};
use crate::http::handlers::carts::load;
use crate::support::catalog;
use crate::support::i18n;

#[laravel::input]
#[validate(anyone)]
pub struct UpdateItem {
    pub cycle: Option<String>,
    pub options: Option<BTreeMap<String, String>>,
    #[validate(max_length(255))]
    pub domain: Option<String>,
    pub domain_mode: Option<String>,
    #[validate(min_value(1), max_value(10))]
    pub years: Option<i32>,
    #[validate(max_length(255))]
    pub epp_code: Option<String>,
    #[validate(min_value(1), max_value(1000))]
    pub quantity: Option<i32>,
    pub fields: Option<BTreeMap<String, String>>,
}

pub async fn update(
    Params((id, key)): Params<(String, String)>,
    Valid(input): Valid<UpdateItem>,
) -> laravel::Result<Redirect> {
    let mut cart = load(&id).await?;
    let back = Redirect::to(format!("/cart/{id}"));

    if cart.completed_at.is_some() {
        return Ok(back);
    }

    let tlds = catalog::tlds().await?;
    let mut linked_domain: Option<Option<CartItem>> = None;

    for item in cart.items.iter_mut() {
        match item {
            CartItem::Product {
                key: item_key,
                product_id,
                cycle,
                options,
                domain,
                quantity,
                fields,
            } if *item_key == key => {
                if let Some(wanted) = input.quantity {
                    let product = catalog::product(*product_id).await?.or_abort(404)?;
                    let limit = product.quantity_limit();
                    if wanted > limit {
                        invalid!(quantity => if limit == 0 {
                            i18n::t_with(":product is sold out right now.", &[("product", &product.name)])
                        } else {
                            i18n::t_with(
                                "You can order up to :limit of :product at a time.",
                                &[("limit", &limit), ("product", &product.name)],
                            )
                        });
                    }
                    *quantity = wanted;
                }
                if let Some(answers) = &input.fields {
                    if answers.len() > 50 || answers.values().any(|value| value.chars().count() > 5000) {
                        invalid!(fields => i18n::t("Your answers are too long."));
                    }
                    *fields = answers.clone();
                }
                if let Some(new_cycle) = &input.cycle {
                    *cycle = new_cycle.clone();
                }
                if let Some(new_options) = &input.options {
                    *options = new_options.clone();
                }
                if let Some(mode) = &input.domain_mode {
                    let name = catalog::normalize_domain(input.domain.as_deref().unwrap_or_default());

                    if mode == "none" {
                        *domain = None;
                        linked_domain = Some(None);
                        continue;
                    }
                    if !is_hostname(&name) {
                        invalid!(domain => i18n::t("Enter a valid domain name, like example.com."));
                    }
                    if mode != "existing" && catalog::split_domain(&name, &tlds).is_none() {
                        invalid!(domain => i18n::t("We don't offer registration for that extension yet."));
                    }

                    *domain = Some(name.clone());
                    linked_domain = Some(match mode.as_str() {
                        "register" | "transfer" => Some(CartItem::Domain {
                            key: cart::new_key(),
                            name,
                            mode: mode.clone(),
                            years: 1,
                            for_key: Some(key.clone()),
                            epp_code: input.epp_code.clone(),
                        }),
                        _ => None,
                    });
                }
            }
            CartItem::Domain {
                key: item_key,
                years,
                epp_code,
                ..
            } if *item_key == key => {
                if let Some(new_years) = input.years {
                    *years = new_years;
                }
                if input.epp_code.is_some() {
                    *epp_code = input.epp_code.clone();
                }
            }
            _ => {}
        }
    }

    if let Some(replacement) = linked_domain {
        cart.items
            .retain(|item| !matches!(item, CartItem::Domain { for_key: Some(for_key), .. } if *for_key == key));
        cart.items.extend(replacement);
    }

    cart::save(&cart).await?;

    Ok(back)
}

pub async fn destroy(Params((id, key)): Params<(String, String)>) -> laravel::Result<Redirect> {
    let mut cart = load(&id).await?;

    cart.items.retain(|item| {
        item.key() != key && !matches!(item, CartItem::Domain { for_key: Some(for_key), .. } if *for_key == key)
    });
    cart::save(&cart).await?;

    Ok(Redirect::to(format!("/cart/{id}")))
}

pub fn is_hostname(name: &str) -> bool {
    let labels: Vec<&str> = name.split('.').collect();

    labels.len() >= 2 && name.len() <= 253 && labels.iter().all(|label| catalog::is_valid_label(label))
}
