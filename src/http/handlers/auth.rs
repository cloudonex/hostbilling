use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::session::Session;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::impersonation;
use crate::models::User;
use crate::support::{audit, i18n};

#[laravel::auth::page(login)]
pub async fn login() -> Page {
    inertia::render("Auth/Login", ())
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
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&key, limit).await??;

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

    if user.is_admin() && user.status != "active" {
        auth.logout().await?;
        invalid!(email => i18n::t("This staff account is switched off. Ask an administrator to switch it back on."));
    }

    if user.is_admin() {
        // The audit middleware only knows who made a request once they are signed in, so staff sign-ins are
        // recorded here.
        let request = login.request();
        audit::record(audit::Entry {
            actor: &user,
            client: None,
            action: "auth.login",
            description: audit::describe("POST", "/login").1,
            subject: None,
            detail: None,
            method: "POST",
            path: "/login",
            ip: Some(request.ip().to_string()),
            user_agent: request.header("user-agent").map(str::to_owned),
        })
        .await?;
        return Ok(Redirect::intended(crate::http::handlers::admin::dashboard::show, ()));
    }

    Ok(Redirect::intended(crate::http::handlers::client::dashboard::show, ()))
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
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
