//! Roles, each a named set of permissions. The Administrator role grants everything and can't be changed.

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde::Serialize;

use crate::support::permissions::GROUPS;
use crate::support::{i18n, keys, permissions};

#[derive(Serialize, db::FromRow)]
pub struct RoleRow {
    pub uuid: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub permissions: serde_json::Value,
    pub administrator: bool,
    pub members: i64,
}

pub async fn index() -> laravel::Result<Page> {
    let roles = db::query!(
        "SELECT r.uuid, r.name, r.description, r.permissions, r.administrator,
            (SELECT COUNT(*) FROM users u WHERE u.staff_role_id = r.id AND u.role = 'admin') AS members
         FROM roles r ORDER BY r.administrator DESC, r.name"
    )
    .select_as::<RoleRow>()
    .await?;
    let groups = groups();

    Ok(inertia::render("Admin/Roles/Index", props! { roles, groups }))
}

pub async fn create() -> Page {
    inertia::render(
        "Admin/Roles/Form",
        props! { role => serde_json::Value::Null, groups => groups() },
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct RoleForm {
    #[validate(required, max_length(80))]
    pub name: String,
    #[validate(max_length(255))]
    pub description: Option<String>,
    #[validate(max_items(100), each(max_length(60)))]
    #[serde(default)]
    pub permissions: Vec<String>,
}

pub async fn store(Valid(form): Valid<RoleForm>) -> laravel::Result<Redirect> {
    let (name, permissions) = checked(&form, None).await?;

    db::query!("INSERT INTO roles (name, description, permissions) VALUES ({name}, {form.description}, {permissions})")
        .insert()
        .await?;
    inertia::flash("success", i18n::t_with("Created the :name role.", &[("name", &name)]))?;

    Ok(Redirect::to("/admin/roles"))
}

pub async fn edit(Params(key): Params<Uuid>) -> laravel::Result<Page> {
    let id = editable(key).await?;
    let role = db::query!(
        "SELECT r.uuid, r.name, r.description, r.permissions, r.administrator,
            (SELECT COUNT(*) FROM users u WHERE u.staff_role_id = r.id AND u.role = 'admin') AS members
         FROM roles r WHERE r.id = {id}"
    )
    .select_one_as::<RoleRow>()
    .await?;

    Ok(inertia::render("Admin/Roles/Form", props! { role, groups => groups() }))
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<RoleForm>) -> laravel::Result<Redirect> {
    let id = editable(key).await?;
    let (name, permissions) = checked(&form, Some(id)).await?;

    db::query!(
        "UPDATE roles SET name = {name}, description = {form.description}, permissions = {permissions},
            updated_at = now() WHERE id = {id}"
    )
    .update()
    .await?;
    inertia::flash("success", i18n::t_with("Saved the :name role.", &[("name", &name)]))?;

    Ok(Redirect::to("/admin/roles"))
}

pub async fn destroy(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = editable(key).await?;
    let in_use: i64 = db::query!("SELECT COUNT(*) FROM users WHERE staff_role_id = {id}")
        .scalar()
        .await?
        .unwrap_or(0);
    if in_use > 0 {
        inertia::flash("error", i18n::t("Give its staff another role before deleting it."))?;
        return Ok(Redirect::to("/admin/roles"));
    }

    db::query!("DELETE FROM roles WHERE id = {id}").delete().await?;
    inertia::flash("success", i18n::t("Role deleted."))?;

    Ok(Redirect::to("/admin/roles"))
}

/// The role's id, unless it is the Administrator role, which stays as it is.
async fn editable(key: Uuid) -> laravel::Result<i64> {
    let id = keys::role(key).await?;
    let administrator: bool = db::query!("SELECT administrator FROM roles WHERE id = {id}")
        .scalar()
        .await?
        .unwrap_or(false);
    laravel::abort_if(administrator, 403)?;

    Ok(id)
}

async fn checked(form: &RoleForm, except: Option<i64>) -> laravel::Result<(String, serde_json::Value)> {
    let name = form.name.trim().to_owned();
    let except = except.unwrap_or(0);
    let taken = db::query!("SELECT 1 FROM roles WHERE lower(name) = lower({name}) AND id <> {except}")
        .select_one()
        .await?
        .is_some();
    if taken {
        invalid!(name => i18n::t("Another role has this name."));
    }

    let mut granted: Vec<&str> = form
        .permissions
        .iter()
        .map(String::as_str)
        .filter(|permission| permissions::exists(permission))
        .collect();
    granted.sort_unstable();
    granted.dedup();

    Ok((name, serde_json::to_value(granted)?))
}

/// The permissions the role form offers, grouped; labels are translation keys.
fn groups() -> serde_json::Value {
    GROUPS
        .iter()
        .map(|(group, permissions)| {
            serde_json::json!({
                "label": group,
                "permissions": permissions
                    .iter()
                    .map(|(key, label)| serde_json::json!({ "key": key, "label": label }))
                    .collect::<Vec<_>>(),
            })
        })
        .collect()
}
