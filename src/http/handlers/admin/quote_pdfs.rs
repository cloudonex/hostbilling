use laravel::http::Download;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::{pdfs, quotes};
use crate::support::keys;

/// The PDF as the client or lead gets it, in their language.
pub async fn show(Params(key): Params<Uuid>) -> laravel::Result<Download> {
    let id = keys::quote(key).await?;
    let quote = quotes::find(id).await?.or_abort(404)?;
    let pdf = pdfs::quote(&quote).await?;

    Ok(Download::new(pdfs::quote_file_name(&quote), pdf))
}
