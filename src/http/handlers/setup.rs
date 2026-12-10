//! First-run setup: a fresh install has no administrator, and the person holding `SETUP_TOKEN` creates the first one.

use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::config::setup::Setup;
use crate::models::User;
use crate::support::{i18n, permissions};

/// Tokens shorter than this are refused, so a placeholder value can't open setup.
const MIN_TOKEN: usize = 24;

pub async fn show(Params(token): Params<String>) -> laravel::Result<Page> {
    open(&token).await?;

    Ok(inertia::render("Auth/Setup", props! { token }))
}

#[laravel::input]
#[validate(anyone)]
pub struct FirstAdmin {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8), confirmed)]
    pub password: Password,
}

pub async fn store(
    auth: Auth<User>,
    Params(token): Params<String>,
    Valid(form): Valid<FirstAdmin>,
) -> laravel::Result<Redirect> {
    open(&token).await?;

    let administrator = permissions::administrator_role().await?;
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        role: "admin",
        staff_role_id: Some(administrator),
    })
    .await?;
    auth.login(&user).await?;

    inertia::flash("success", i18n::t("Welcome! Your administrator account is ready."))?;

    Ok(Redirect::to("/admin"))
}

/// Setup is open only with the configured token, and only until an administrator exists. Anything else is a 404,
/// so the page gives nothing away.
async fn open(token: &str) -> laravel::Result<()> {
    let configured = laravel::config().section::<Setup>().token.clone().unwrap_or_default();
    let has_admin: bool = db::query!("SELECT EXISTS (SELECT 1 FROM users WHERE role = 'admin')")
        .scalar()
        .await?
        .unwrap_or(true);

    if configured.len() < MIN_TOKEN || !same(configured.as_bytes(), token.as_bytes()) || has_admin {
        return Err(laravel::abort(404));
    }

    Ok(())
}

/// Compares in constant time, so response timing doesn't reveal how much of a guess was right.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}
