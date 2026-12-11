use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::session::Session;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::impersonation;
use crate::models::User;
use crate::support::{audit, i18n};

/// The key under which `Authenticate` remembers the page a guest wanted.
const INTENDED: &str = "url.intended";

/// The client sign-in. A guest sent here from an admin page goes to the staff sign-in instead.
#[laravel::auth::page(login)]
pub async fn login(session: Session) -> Response {
    let wanted_admin = session.get::<String>(INTENDED).is_some_and(|url| {
        url.split_once("://")
            .map_or(url.as_str(), |(_, rest)| rest)
            .contains("/admin")
    });
    if wanted_admin {
        return Redirect::to("/admin/login").into_response();
    }

    inertia::render("Auth/Login", props! { area => "client" }).into_response()
}

/// The staff sign-in, apart from the clients'.
pub async fn admin_login() -> Page {
    inertia::render("Auth/Login", props! { area => "admin" })
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

pub async fn authenticate(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    sign_in(auth, login, false).await
}

pub async fn authenticate_admin(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    sign_in(auth, login, true).await
}

/// Each sign-in page only takes its own kind of account; the other kind gets the same answer as a wrong password, so
/// neither page reveals who is on the team.
async fn sign_in(auth: Auth<User>, login: ValidRequest<Login>, staff: bool) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&key, limit).await??;

    let other_kind = User::query()
        .filter(User::email.eq(&login.email))
        .first()
        .await?
        .is_some_and(|user| user.is_admin() != staff);
    if other_kind {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => i18n::t("These credentials do not match our records."));
    }

    let user = match auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        Ok(user) => user,
        Err(error) => {
            rate_limit::hit(&key, limit).await?;
            return Err(error);
        }
    };

    rate_limit::clear(&key).await?;

    if !user.is_admin() {
        return Ok(Redirect::intended(crate::http::handlers::client::dashboard::show, ()));
    }
    if user.status != "active" {
        auth.logout().await?;
        invalid!(email => i18n::t("This staff account is switched off. Ask an administrator to switch it back on."));
    }

    // The audit middleware only knows who made a request once they are signed in, so staff sign-ins are recorded
    // here.
    let request = login.request();
    audit::record(audit::Entry {
        actor: &user,
        client: None,
        action: "auth.login",
        description: audit::describe("POST", "/admin/login").1,
        subject: None,
        detail: None,
        method: "POST",
        path: "/admin/login",
        ip: Some(request.ip().to_string()),
        user_agent: request.header("user-agent").map(str::to_owned),
    })
    .await?;

    Ok(Redirect::intended(crate::http::handlers::admin::dashboard::show, ()))
}

pub async fn register() -> Page {
    inertia::render("Auth/Register", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8), confirmed)]
    pub password: Password,
    #[validate(max_length(255))]
    pub company: Option<String>,
    #[transform(uppercase)]
    #[validate(max_length(2))]
    pub country: Option<String>,
    #[validate(max_length(120))]
    pub state: Option<String>,
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Registration>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        company: form.company.clone(),
        country: form.country.clone(),
        state: form.state.clone(),
    })
    .await?;

    auth.login(&user).await?;

    Ok(Redirect::to("/client"))
}

/// An administrator signed in as a client goes back to their own account instead of being signed out.
pub async fn logout(auth: Auth<User>, session: Session, inertia: Inertia) -> laravel::Result<Redirect> {
    if impersonation::impersonator(&session).await?.is_some() {
        return impersonation::destroy(auth, session).await;
    }
    let staff = auth.user().await?.is_some_and(|user| user.is_admin());
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to(if staff { "/admin/login" } else { "/" }))
}
