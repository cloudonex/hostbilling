//! The people who run the business, each with a role. Only administrators reach these pages.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::User;
use crate::support::{i18n, keys};

#[derive(Serialize, db::FromRow)]
pub struct StaffRow {
    pub uuid: Uuid,
    pub name: String,
    pub email: String,
    pub status: String,
    pub role: Option<String>,
    pub administrator: bool,
    pub last_seen: Option<Timestamp>,
}

#[derive(Serialize, db::FromRow)]
pub struct RoleOption {
    pub id: i64,
    pub name: String,
    pub administrator: bool,
}

pub async fn index() -> laravel::Result<Page> {
    let staff = db::query!(
        "SELECT u.uuid, u.name, u.email, u.status, r.name AS role, COALESCE(r.administrator, FALSE) AS administrator,
            (SELECT MAX(created_at) FROM audit_logs a WHERE a.actor_id = u.id) AS last_seen
         FROM users u LEFT JOIN roles r ON r.id = u.staff_role_id
         WHERE u.role = 'admin'
         ORDER BY u.status, u.name"
    )
    .select_as::<StaffRow>()
    .await?;

    Ok(inertia::render("Admin/Staff/Index", props! { staff }))
}

pub async fn create() -> laravel::Result<Page> {
    let roles = role_options().await?;

    Ok(inertia::render(
        "Admin/Staff/Form",
        props! { member => serde_json::Value::Null, roles },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StaffForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(min_length(10))]
    pub password: Option<Password>,
    pub role_id: i64,
    #[validate(required, one_of("active", "inactive"))]
    pub status: String,
}

pub async fn store(Valid(form): Valid<StaffForm>) -> laravel::Result<Redirect> {
    let Some(password) = form.password.clone() else {
        invalid!(password => i18n::t("Choose a password of at least 10 characters."));
    };
    unique_email(&form.email, None).await?;
    known_role(form.role_id).await?;

    create!(User {
        name: &form.name,
        email: &form.email,
        password: &password,
        role: "admin",
        staff_role_id: Some(form.role_id),
        status: form.status.clone(),
        email_verified_at: laravel::now(),
    })
    .await?;
    inertia::flash(
        "success",
        i18n::t_with("Added :name to the staff.", &[("name", &form.name)]),
    )?;

    Ok(Redirect::to("/admin/staff"))
}

pub async fn edit(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = keys::staff(key).await?;
    let user = User::find(id as u64).await?.or_abort(404)?;
    let roles = role_options().await?;
    let member = serde_json::json!({
        "uuid": user.uuid, "name": user.name, "email": user.email, "status": user.status,
        "role_id": user.staff_role_id,
    });

    Ok(inertia::render("Admin/Staff/Form", props! { member, roles }))
}

pub async fn update(
    Authenticated(me): Authenticated<User>,
    Params(key): Params<Uuid>,
    Valid(form): Valid<StaffForm>,
) -> laravel::Result<Redirect> {
    let id = keys::staff(key).await?;
    let mut user = User::find(id as u64).await?.or_abort(404)?;
    unique_email(&form.email, Some(id)).await?;
    let administrator = known_role(form.role_id).await?;

    if user.id == me.id && (form.status != "active" || !administrator) {
        invalid!(role_id => i18n::t("You can't take away your own access. Ask another administrator."));
    }
    if !(administrator && form.status == "active") && last_administrator(id).await? {
        invalid!(role_id => i18n::t("Keep at least one active administrator."));
    }

    let name = form.name.clone();
    match form.password {
        Some(password) => {
            update!(user {
                name: form.name,
                email: form.email,
                password: &password,
                staff_role_id: Some(form.role_id),
                status: form.status,
            })
            .await?
        }
        None => {
            update!(user {
                name: form.name,
                email: form.email,
                staff_role_id: Some(form.role_id),
                status: form.status,
            })
            .await?
        }
    };
    inertia::flash("success", i18n::t_with("Saved :name.", &[("name", &name)]))?;

    Ok(Redirect::to("/admin/staff"))
}

pub async fn role_options() -> laravel::Result<Vec<RoleOption>> {
    db::query!("SELECT id, name, administrator FROM roles ORDER BY administrator DESC, name")
        .select_as()
        .await
}

async fn unique_email(email: &str, except: Option<i64>) -> laravel::Result<()> {
    let except = except.unwrap_or(0);
    let taken = db::query!("SELECT 1 FROM users WHERE email = {email} AND id <> {except}")
        .select_one()
        .await?
        .is_some();
    if taken {
        invalid!(email => i18n::t("Someone already uses this email."));
    }

    Ok(())
}

/// Whether the role grants everything; a role that doesn't exist is refused.
async fn known_role(id: i64) -> laravel::Result<bool> {
    let administrator: Option<bool> = db::query!("SELECT administrator FROM roles WHERE id = {id}")
        .scalar()
        .await?;
    match administrator {
        Some(administrator) => Ok(administrator),
        None => invalid!(role_id => i18n::t("Choose a role.")),
    }
}

/// The member is the only active administrator left.
async fn last_administrator(id: i64) -> laravel::Result<bool> {
    let others: i64 = db::query!(
        "SELECT COUNT(*) FROM users u JOIN roles r ON r.id = u.staff_role_id
         WHERE u.role = 'admin' AND u.status = 'active' AND r.administrator AND u.id <> {id}"
    )
    .scalar()
    .await?
    .unwrap_or(0);

    Ok(others == 0)
}
