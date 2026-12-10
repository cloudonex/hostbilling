use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::cart::{CartItem, Catalog};
use crate::actions::{orders, tax_ids};
use crate::http::handlers::carts::{SESSION_KEY, load};
use crate::models::User;
use crate::support::i18n;
use crate::support::settings;

#[laravel::input]
#[validate(anyone)]
pub struct Checkout {
    #[validate(required, one_of("stripe", "paypal", "manual"))]
    pub payment_method: String,
    pub account: Option<String>,
    #[validate(max_length(255))]
    pub name: Option<String>,
    #[transform(lowercase)]
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    pub password: Option<Password>,
    #[validate(max_length(255))]
    pub company: Option<String>,
    #[validate(max_length(50))]
    pub phone: Option<String>,
    #[transform(uppercase)]
    #[validate(max_length(2))]
    pub country: Option<String>,
    #[validate(max_length(120))]
    pub state: Option<String>,
    #[validate(max_length(50))]
    pub tax_id: Option<String>,
    #[serde(default)]
    pub accept_terms: bool,
}

pub async fn store(
    Params(id): Params<String>,
    auth: Auth<User>,
    session: Session,
    checkout: ValidRequest<Checkout>,
) -> laravel::Result<Redirect> {
    let cart = load(&id).await?;

    if cart.completed_at.is_some() {
        return Ok(Redirect::to("/client"));
    }
    if cart.items.is_empty() {
        invalid!(payment_method => i18n::t("Your cart is empty."));
    }
    if !checkout.accept_terms {
        invalid!(accept_terms => i18n::t("Please accept the terms of service to continue."));
    }

    let settings = settings::get().await?;
    let method_enabled = match checkout.payment_method.as_str() {
        "stripe" => settings.stripe_enabled,
        "paypal" => settings.paypal_enabled,
        _ => settings.manual_enabled,
    };
    if !method_enabled {
        invalid!(payment_method => i18n::t("That payment method isn't available."));
    }

    check_items(&cart.items).await?;

    let user = match auth.user().await? {
        Some(user) => user,
        None => sign_in_or_register(&auth, &checkout).await?,
    };

    let ip = Some(checkout.request().ip().to_string());
    let placed = orders::place(&cart, user.id as i64, &checkout.payment_method, ip).await?;
    session.forget(SESSION_KEY);

    let invoice = &placed.invoice;
    let refreshed = crate::actions::invoices::find(invoice.id).await?.or_abort(404)?;

    if refreshed.status == "paid" || checkout.payment_method == "manual" {
        return Ok(Redirect::to(format!("/client/invoices/{}?placed=1", invoice.uuid)));
    }

    Ok(Redirect::to(format!(
        "/client/invoices/{}/pay/{}",
        invoice.uuid, checkout.payment_method
    )))
}

/// Everything a cart needs before it becomes an order: domains for hosting, answers to required questions, stock.
async fn check_items(items: &[CartItem]) -> laravel::Result<()> {
    let catalog = Catalog::for_items(items).await?;

    for item in items {
        let CartItem::Product {
            product_id,
            domain,
            quantity,
            fields,
            ..
        } = item
        else {
            continue;
        };
        let Some(product) = catalog.product(*product_id) else {
            invalid!(payment_method => i18n::t("A product in your cart is no longer available. Remove it to continue."));
        };

        if product.requires_domain && domain.is_none() {
            invalid!(domain => i18n::t_with("Choose a domain for :product before you check out.", &[("product", &product.name)]));
        }
        for field in &product.custom_fields {
            if let Err(message) = field.check(fields.get(&field.key).map(String::as_str)) {
                invalid!(fields => format!("{}: {message}", product.name));
            }
        }
        if *quantity > product.quantity_limit() {
            invalid!(quantity => match product.stock {
                Some(stock) if stock < *quantity => i18n::t_with(
                    "Only :count of :product left in stock.",
                    &[("count", &stock.max(0)), ("product", &product.name)],
                ),
                _ => i18n::t_with(
                    "You can order up to :limit of :product.",
                    &[("limit", &product.quantity_limit()), ("product", &product.name)],
                ),
            });
        }
    }

    Ok(())
}

async fn sign_in_or_register(auth: &Auth<User>, checkout: &ValidRequest<Checkout>) -> laravel::Result<User> {
    let (Some(email), Some(password)) = (checkout.email.as_ref(), checkout.password.as_ref()) else {
        invalid!(email => i18n::t("Enter your email address and a password."));
    };

    if checkout.account.as_deref() == Some("login") {
        return auth.attempt(email, password).await;
    }

    let Some(name) = checkout.name.as_ref().filter(|name| !name.trim().is_empty()) else {
        invalid!(name => i18n::t("Enter your full name."));
    };
    if User::query().filter(User::email.eq(email.as_str())).exists().await? {
        invalid!(email => i18n::t("An account with this email already exists. Sign in instead."));
    }
    if password.as_str().len() < 8 {
        invalid!(password => i18n::t("Use at least 8 characters for your password."));
    }

    let checked = tax_ids::check(checkout.tax_id.as_deref(), checkout.country.as_deref()).await?;
    let user = create!(User {
        name: name.trim(),
        email: email.as_str(),
        password: password,
        company: checkout.company.clone(),
        phone: checkout.phone.clone(),
        country: checkout.country.clone(),
        state: checkout.state.clone(),
        tax_id: checked.tax_id,
        tax_id_status: checked.status,
    })
    .await?;

    auth.login(&user).await?;

    Ok(user)
}
