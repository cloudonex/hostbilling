use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::session::Session;
use laravel::str::Uuid;
use serde::Serialize;

use crate::actions::cart::{self, Cart, CartItem, Catalog};
use crate::http::middleware::AFFILIATE_KEY;
use crate::models::User;
use crate::support::catalog::{self, CustomField, Price, ProductOption};
use crate::support::i18n;
use crate::support::markdown;
use crate::support::{cycle, settings, tax};

pub const SESSION_KEY: &str = "cart_id";

#[derive(Serialize)]
struct ProductChoices {
    id: i64,
    name: String,
    kind: String,
    tagline: Option<String>,
    features: Vec<String>,
    requires_domain: bool,
    free_domain: bool,
    hosting: bool,
    delivery: String,
    quantity_limit: i32,
    custom_fields: Vec<CustomField>,
    prices: Vec<Price>,
    options: Vec<ProductOption>,
}

#[derive(Serialize)]
struct PaymentMethod {
    id: &'static str,
    name: String,
    /// Safe HTML; the manual method's instructions are written in markdown.
    description: String,
}

/// Where a visitor not yet signed in says they are, so the cart can show their taxes before checkout.
#[laravel::query]
pub struct TaxLocation {
    pub country: Option<String>,
    pub state: Option<String>,
    pub tax_id: Option<String>,
}

pub async fn show(
    Params(id): Params<String>,
    session: Session,
    auth: Auth<User>,
    Query(location): Query<TaxLocation>,
) -> laravel::Result<Response> {
    let cart = load(&id).await?;

    if cart.completed_at.is_some() {
        session.forget(SESSION_KEY);
        return Ok(Redirect::to("/client").into_response());
    }

    session.put(SESSION_KEY, cart.id.to_string());

    let settings = settings::get().await?;
    let customer = match auth.user().await? {
        Some(user) => tax::Customer::of(&user),
        None => tax::Customer {
            country: location.country,
            state: location.state,
            tax_id: location.tax_id.filter(|id| !id.trim().is_empty()),
            exempt: false,
        },
    };
    let priced = cart::price(&cart, &customer).await?;
    let catalog = Catalog::for_items(&cart.items).await?;
    let products: Vec<ProductChoices> = catalog
        .products
        .iter()
        .map(|product| ProductChoices {
            id: product.id,
            name: product.name.clone(),
            kind: product.kind.clone(),
            tagline: product.tagline.clone(),
            features: product.features.clone(),
            requires_domain: product.requires_domain,
            free_domain: product.free_domain,
            hosting: product.is_hosting(),
            delivery: product.delivery.clone(),
            quantity_limit: product.quantity_limit(),
            custom_fields: product.custom_fields.clone(),
            prices: catalog
                .prices
                .iter()
                .filter(|price| price.product_id == product.id)
                .cloned()
                .collect(),
            options: catalog
                .options
                .iter()
                .filter(|option| option.product_id == product.id)
                .cloned()
                .collect(),
        })
        .collect();

    let mut methods = Vec::new();
    if settings.stripe_enabled {
        methods.push(PaymentMethod {
            id: "stripe",
            name: i18n::t("Credit or debit card"),
            description: markdown::to_html(&i18n::t(
                "Visa, Mastercard, Amex and more, processed securely by Stripe.",
            )),
        });
    }
    if settings.paypal_enabled {
        methods.push(PaymentMethod {
            id: "paypal",
            name: "PayPal".into(),
            description: markdown::to_html(&i18n::t("Pay with your PayPal balance or linked cards.")),
        });
    }
    if settings.manual_enabled {
        methods.push(PaymentMethod {
            id: "manual",
            name: settings.manual_title.clone(),
            description: markdown::to_html(&settings.manual_instructions),
        });
    }

    let cart_id = cart.id.to_string();
    let items = &cart.items;
    let tlds = &catalog.tlds;
    let cycles: Vec<(&str, String)> = cycle::all()
        .into_iter()
        .map(|name| (name, cycle::label(name)))
        .collect();

    Ok(inertia::render(
        "Cart/Show",
        props! { cart_id, items, priced, products, tlds, methods, cycles },
    )
    .into_response())
}

/// `/order/{product}`: put the plan in the visitor's cart and open it.
pub async fn order(
    Params(slug): Params<String>,
    Query(choice): Query<OrderChoice>,
    auth: Auth<User>,
    session: Session,
) -> laravel::Result<Redirect> {
    let mut product = catalog::product_by_slug(&slug).await?.or_abort(404)?;
    product.localize();
    if product.quantity_limit() < 1 {
        inertia::flash(
            "error",
            i18n::t_with(":product is sold out right now.", &[("product", &product.name)]),
        )?;
        return Ok(Redirect::back());
    }
    let prices = catalog::prices(&[product.id]).await?;
    let default_cycle = prices
        .iter()
        .find(|price| price.cycle == "annually")
        .or(prices.last())
        .map(|price| price.cycle.clone())
        .or_abort(404)?;
    let cycle = choice
        .cycle
        .filter(|cycle| prices.iter().any(|price| &price.cycle == cycle))
        .unwrap_or(default_cycle);

    let mut cart = current_or_new(&session, &auth).await?;

    if !cart
        .items
        .iter()
        .any(|item| matches!(item, CartItem::Product { product_id, .. } if *product_id == product.id))
    {
        cart.items.push(CartItem::Product {
            key: cart::new_key(),
            product_id: product.id,
            cycle,
            options: BTreeMap::new(),
            domain: None,
            quantity: 1,
            fields: BTreeMap::new(),
        });
        cart::save(&cart).await?;
    }

    Ok(Redirect::to(format!("/cart/{}", cart.id)))
}

#[laravel::query]
pub struct OrderChoice {
    pub cycle: Option<String>,
}

pub async fn current(session: Session) -> laravel::Result<Redirect> {
    match session.get::<String>(SESSION_KEY) {
        Some(id) => Ok(Redirect::to(format!("/cart/{id}"))),
        None => Ok(Redirect::to("/")),
    }
}

pub async fn load(id: &str) -> laravel::Result<Cart> {
    let uuid: Uuid = id.parse().map_err(|_| laravel::abort(404))?;

    cart::find(&uuid).await?.or_abort(404)
}

pub async fn current_or_new(session: &Session, auth: &Auth<User>) -> laravel::Result<Cart> {
    if let Some(id) = session.get::<String>(SESSION_KEY)
        && let Ok(uuid) = id.parse::<Uuid>()
        && let Some(cart) = cart::find(&uuid).await?
        && cart.completed_at.is_none()
    {
        return Ok(cart);
    }

    let user_id = auth.id().await?.map(|id| id as i64);
    let cart = cart::create(user_id, session.get::<i64>(AFFILIATE_KEY)).await?;
    session.put(SESSION_KEY, cart.id.to_string());

    Ok(cart)
}
