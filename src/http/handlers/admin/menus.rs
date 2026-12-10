use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;

use crate::support::menus;
use crate::support::{content, i18n};

#[derive(Serialize, db::FromRow)]
struct PageOption {
    id: i64,
    title: String,
    slug: String,
    published: bool,
    is_home: bool,
}

#[derive(Serialize, db::FromRow)]
struct GroupOption {
    id: i64,
    name: String,
    slug: String,
    storefront: String,
    hidden: bool,
}

pub async fn edit() -> laravel::Result<Page> {
    let header = menus::items("header").await?;
    let footer = menus::items("footer").await?;
    let pages =
        db::query!("SELECT id, uuid, title, slug, published, is_home FROM pages ORDER BY is_home DESC, sort, title")
            .select_as::<PageOption>()
            .await?;
    let groups = db::query!("SELECT id, uuid, name, slug, storefront, hidden FROM product_groups ORDER BY sort, id")
        .select_as::<GroupOption>()
        .await?;
    let languages = content::language_options().await?;

    Ok(inertia::render(
        "Admin/Menus",
        props! { header, footer, pages, groups, languages },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct MenuForm {
    #[serde(default)]
    pub header: Vec<Value>,
    #[serde(default)]
    pub footer: Vec<Value>,
}

pub async fn update(Valid(form): Valid<MenuForm>) -> laravel::Result<Redirect> {
    let header = menus::clean(&form.header, false)?;
    let footer = menus::clean(&form.footer, false)?;

    menus::save("header", &header).await?;
    menus::save("footer", &footer).await?;
    inertia::flash("success", i18n::t("Menus saved."))?;

    Ok(Redirect::to("/admin/menus"))
}
