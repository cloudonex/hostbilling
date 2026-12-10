use laravel::http::Download;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::{invoice_pdfs, invoices};
use crate::support::keys;

/// The PDF as the client gets it, in their language.
pub async fn show(Params(key): Params<Uuid>) -> laravel::Result<Download> {
    let id = keys::invoice(key).await?;
    let invoice = invoices::find(id).await?.or_abort(404)?;
    let pdf = invoice_pdfs::render(&invoice).await?;

    Ok(Download::new(invoice_pdfs::file_name(&invoice), pdf))
}
