use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::{activity, media};
use crate::models::{Service, User};
use crate::support::{catalog, keys};

/// Hands a customer with an active service the product's file, keeping its location out of the page.
pub async fn show(Authenticated(user): Authenticated<User>, Params(key): Params<Uuid>) -> laravel::Result<Response> {
    let id = keys::service(key).await?;
    let service = Service::find_for_user(id, user.id as i64).await?.or_abort(404)?;
    if service.status != "active" {
        laravel::abort!(404);
    }
    let product = catalog::product(service.product_id).await?.or_abort(404)?;
    let file = match product.download_media_id {
        Some(media_id) => media::find(media_id).await?,
        None => None,
    };
    if file.is_none() && product.download_url.is_none() {
        laravel::abort!(404);
    }

    activity::log(
        Some(service.user_id),
        Some(user.id as i64),
        "service.downloaded",
        &format!("Downloaded {} for service #{}", product.name, service.id),
    )
    .await?;

    match (file, product.download_url) {
        (Some(file), _) => media::download(&file).await,
        (None, Some(url)) => Ok(Redirect::to(url).into_response()),
        (None, None) => Err(laravel::abort(404)),
    }
}
