use laravel::prelude::*;

use crate::actions::cart;
use crate::http::handlers::carts::load;

#[laravel::input]
#[validate(anyone)]
pub struct ApplyCoupon {
    #[transform(uppercase)]
    #[validate(required, max_length(60))]
    pub code: String,
}

pub async fn store(Params(id): Params<String>, Valid(input): Valid<ApplyCoupon>) -> laravel::Result<Redirect> {
    let mut cart = load(&id).await?;
    cart.coupon_code = Some(input.code);
    cart::save(&cart).await?;

    Ok(Redirect::to(format!("/cart/{id}")))
}

pub async fn destroy(Params(id): Params<String>) -> laravel::Result<Redirect> {
    let mut cart = load(&id).await?;
    cart.coupon_code = None;
    cart::save(&cart).await?;

    Ok(Redirect::to(format!("/cart/{id}")))
}
