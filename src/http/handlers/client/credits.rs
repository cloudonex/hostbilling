use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::invoices::{self, NewItem};
use crate::models::User;
use crate::support::keys;

#[laravel::input]
#[validate(authenticated)]
pub struct AddFunds {
    /// Cents.
    #[validate(required, min_value(500), max_value(1000000))]
    pub amount: i64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<AddFunds>,
) -> laravel::Result<Redirect> {
    let user_id = user.id as i64;
    let item = NewItem::manual("Add funds to account credit", input.amount)
        .related("addfunds", user_id)
        .untaxed();
    let invoice = invoices::create(user_id, vec![item], Some(laravel::time::today()), None).await?;

    let key = keys::invoice_key(invoice.id).await?;

    Ok(Redirect::to(format!("/client/invoices/{key}")))
}
