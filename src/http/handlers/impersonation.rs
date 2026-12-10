//! Staff signing in as one of their clients to see the client area as they do, and coming back.

use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::str::Uuid;

use crate::actions::activity;
use crate::models::User;
use crate::support::{i18n, keys};

/// The session key holding the id of the administrator who is signed in as a client.
pub const IMPERSONATOR: &str = "impersonator_id";

/// Signs the administrator in as the client. Only clients: an administrator can't become another administrator.
pub async fn store(auth: Auth<User>, session: Session, Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::client(key).await?;
    let admin = auth.user().await?.or_abort(403)?;
    let client = User::find(id as u64).await?.or_abort(404)?;
    laravel::abort_if(client.is_admin(), 403)?;

    auth.login(&client).await?;
    session.put(IMPERSONATOR, admin.id as i64);
    activity::log(
        Some(client.id as i64),
        Some(admin.id as i64),
        "client.impersonated",
        &format!("{} signed in as this client", admin.name),
    )
    .await?;

    Ok(Redirect::to("/client"))
}

/// Ends it: the administrator is signed back in and returns to the client's page.
pub async fn destroy(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let Some(client) = auth.user().await? else {
        return Ok(Redirect::to("/login"));
    };
    let Some(admin) = impersonator(&session).await? else {
        return Ok(Redirect::to("/client"));
    };

    session.forget(IMPERSONATOR);
    auth.login(&admin).await?;
    inertia::flash("success", i18n::t("You're back in your own account."))?;

    Ok(Redirect::to(format!("/admin/clients/{}", client.uuid)))
}

/// The administrator behind this session, if one is signed in as a client and is still an administrator.
pub async fn impersonator(session: &Session) -> laravel::Result<Option<User>> {
    let Some(id) = session.get::<i64>(IMPERSONATOR) else {
        return Ok(None);
    };

    Ok(User::find(id as u64).await?.filter(User::is_admin))
}
