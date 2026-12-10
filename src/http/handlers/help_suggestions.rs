//! Articles matching what someone is typing, for the help centre search box and the ticket form.

use laravel::auth::Auth;
use laravel::prelude::*;

use crate::actions::help::{self, Listed};
use crate::http::handlers::help::{HelpSearch, reader};
use crate::models::User;

pub async fn index(auth: Auth<User>, Query(search): Query<HelpSearch>) -> laravel::Result<Json<Vec<Listed>>> {
    let reader = reader(&auth).await?;
    let q: String = search.q.unwrap_or_default().chars().take(120).collect();

    Ok(Json(help::search(&q, reader, 6).await?))
}
