use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::{invoices, pdfs};
use crate::models::User;
use crate::support::keys;

pub async fn show(Authenticated(user): Authenticated<User>, Params(key): Params<Uuid>) -> laravel::Result<Download> {
    let id = keys::invoice(key).await?;
    let invoice = invoices::find(id)
        .await?
        .filter(|invoice| invoice.user_id == user.id as i64)
        .or_abort(404)?;
    let pdf = pdfs::invoice(&invoice).await?;

    Ok(Download::new(pdfs::invoice_file_name(&invoice), pdf))
}
