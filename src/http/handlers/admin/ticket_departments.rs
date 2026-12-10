//! Where tickets go. Clients choose among the visible departments; each can have its own inbox.

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde::Serialize;

use crate::support::{i18n, keys, settings};

#[derive(Serialize, db::FromRow)]
pub struct DepartmentRow {
    pub uuid: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub email: Option<String>,
    pub visible: bool,
    pub sort: i32,
    pub tickets: i64,
}

pub async fn index() -> laravel::Result<Page> {
    let departments = db::query!(
        "SELECT d.uuid, d.name, d.description, d.email, d.visible, d.sort,
            (SELECT COUNT(*) FROM tickets t WHERE t.department_id = d.id) AS tickets
         FROM ticket_departments d ORDER BY d.sort, d.name"
    )
    .select_as::<DepartmentRow>()
    .await?;
    let support = settings::support().await?;

    Ok(inertia::render(
        "Admin/Support/Departments",
        props! { departments, support },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DepartmentForm {
    #[validate(required, max_length(80))]
    pub name: String,
    #[validate(max_length(255))]
    pub description: Option<String>,
    #[transform(lowercase)]
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    #[serde(default)]
    pub visible: bool,
    #[serde(default)]
    pub sort: i32,
}

pub async fn store(Valid(form): Valid<DepartmentForm>) -> laravel::Result<Redirect> {
    let name = unique_name(&form.name, None).await?;
    let email = form.email.filter(|email| !email.trim().is_empty());

    db::query!(
        "INSERT INTO ticket_departments (name, description, email, visible, sort)
         VALUES ({name}, {form.description}, {email}, {form.visible}, {form.sort})"
    )
    .insert()
    .await?;
    inertia::flash(
        "success",
        i18n::t_with("Added the :name department.", &[("name", &name)]),
    )?;

    Ok(Redirect::to("/admin/ticket-departments"))
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<DepartmentForm>) -> laravel::Result<Redirect> {
    let id = keys::department(key).await?;
    let name = unique_name(&form.name, Some(id)).await?;
    let email = form.email.filter(|email| !email.trim().is_empty());

    db::query!(
        "UPDATE ticket_departments SET name = {name}, description = {form.description}, email = {email},
            visible = {form.visible}, sort = {form.sort}, updated_at = now()
         WHERE id = {id}"
    )
    .update()
    .await?;
    inertia::flash(
        "success",
        i18n::t_with("Saved the :name department.", &[("name", &name)]),
    )?;

    Ok(Redirect::to("/admin/ticket-departments"))
}

pub async fn destroy(Params(key): Params<Uuid>) -> laravel::Result<Redirect> {
    let id = keys::department(key).await?;
    let used: i64 = db::query!("SELECT COUNT(*) FROM tickets WHERE department_id = {id}")
        .scalar()
        .await?
        .unwrap_or(0);
    let departments: i64 = db::query!("SELECT COUNT(*) FROM ticket_departments")
        .scalar()
        .await?
        .unwrap_or(0);
    if used > 0 {
        inertia::flash(
            "error",
            i18n::t("Move its tickets to another department, or hide it from clients instead."),
        )?;
    } else if departments <= 1 {
        inertia::flash("error", i18n::t("Keep at least one department."))?;
    } else {
        db::query!("DELETE FROM ticket_departments WHERE id = {id}")
            .delete()
            .await?;
        inertia::flash("success", i18n::t("Department deleted."))?;
    }

    Ok(Redirect::to("/admin/ticket-departments"))
}

async fn unique_name(name: &str, except: Option<i64>) -> laravel::Result<String> {
    let name = name.trim().to_owned();
    let except = except.unwrap_or(0);
    let taken = db::query!("SELECT 1 FROM ticket_departments WHERE lower(name) = lower({name}) AND id <> {except}")
        .select_one()
        .await?
        .is_some();
    if taken {
        invalid!(name => i18n::t("Another department has this name."));
    }

    Ok(name)
}
