use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::validation::invalid;

use crate::actions::cart::{self, CartItem};
use crate::http::handlers::carts::current_or_new;
use crate::models::User;
use crate::support::catalog;
use crate::support::i18n;

#[laravel::input]
#[validate(anyone)]
pub struct AddDomain {
    #[validate(required, max_length(255))]
    pub domain: String,
    #[validate(required, one_of("register", "transfer"))]
    pub mode: String,
}

/// Adds a domain from the search page to the visitor's cart.
pub async fn store(auth: Auth<User>, session: Session, Valid(input): Valid<AddDomain>) -> laravel::Result<Redirect> {
    let name = catalog::normalize_domain(&input.domain);
    let tlds = catalog::tlds().await?;

    if catalog::split_domain(&name, &tlds).is_none() {
        invalid!(domain => i18n::t("We don't offer that domain extension."));
    }

    let mut cart = current_or_new(&session, &auth).await?;

    if !cart
        .items
        .iter()
        .any(|item| matches!(item, CartItem::Domain { name: existing, .. } if *existing == name))
    {
        cart.items.push(CartItem::Domain {
            key: cart::new_key(),
            name,
            mode: input.mode,
            years: 1,
            for_key: None,
            epp_code: None,
        });
        cart::save(&cart).await?;
    }

    Ok(Redirect::to(format!("/cart/{}", cart.id)))
}
