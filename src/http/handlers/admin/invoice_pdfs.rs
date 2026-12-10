use laravel::http::Download;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::{invoices, pdfs};
use crate::support::keys;

/// The PDF as the client gets it, in their language.
pub async fn show(Params(key): Params<Uuid>) -> laravel::Result<Download> {
    let id = keys::invoice(key).await?;
    let invoice = invoices::find(id).await?.or_abort(404)?;
    let pdf = pdfs::invoice(&invoice).await?;

    Ok(Download::new(pdfs::invoice_file_name(&invoice), pdf))
}
