//! "Was this article helpful?"

use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::session::Session;

use crate::actions::help;
use crate::http::handlers::help::{reader, voter};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Vote {
    pub helpful: bool,
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Params(slug): Params<String>,
    Valid(form): Valid<Vote>,
) -> laravel::Result<Redirect> {
    let reader = reader(&auth).await?;
    let article = help::article(&slug, reader).await?.or_abort(404)?;
    let user = auth.user().await?;
    let voter = voter(user.as_ref(), &session, true).or_abort(403)?;
    if article.published {
        help::vote(article.id, &voter, form.helpful).await?;
    }

    Ok(Redirect::back())
}
