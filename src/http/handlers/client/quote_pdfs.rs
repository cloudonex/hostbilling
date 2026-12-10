use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::{pdfs, quotes};
use crate::models::User;
use crate::support::keys;

pub async fn show(Authenticated(user): Authenticated<User>, Params(key): Params<Uuid>) -> laravel::Result<Download> {
    let id = keys::quote(key).await?;
    let quote = quotes::find(id)
        .await?
        .filter(|quote| quote.user_id == Some(user.id as i64) && quote.status != "draft")
        .or_abort(404)?;
    let pdf = pdfs::quote(&quote).await?;

    Ok(Download::new(pdfs::quote_file_name(&quote), pdf))
}
