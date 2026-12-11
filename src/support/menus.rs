//! The site's header and footer menus.
//!
//! A menu is a list of items; each top-level item can hold one level of submenu items. In the header,
//! an item with submenu items becomes a dropdown; in the footer, each top-level item is a column.
//! Until an admin saves a menu, `default_items` builds the menus the site has always shown.

use std::collections::BTreeMap;

use laravel::db;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::support::blocks::safe_url;
use crate::support::content::Version;
use crate::support::i18n::tk;
use crate::support::{catalog, i18n};

pub const LOCATIONS: [&str; 2] = ["header", "footer"];
const MAX_ITEMS: usize = 30;
const MAX_LABEL: usize = 100;

/// A saved menu item.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    /// `page`, `group`, `link` (a custom URL) or `heading` (opens its submenu, links nowhere).
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Shown instead of the page or group name; required for links and headings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The label in other languages, by language code.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub labels: BTreeMap<String, String>,
    #[serde(default)]
    pub new_tab: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Item>,
}

/// A menu item as the site shows it, in the visitor's language.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Link {
    pub label: String,
    /// `None` for a heading that only opens its submenu.
    pub url: Option<String>,
    pub new_tab: bool,
    pub children: Vec<Link>,
}

/// The saved items of a menu, or the default ones if it was never saved.
pub async fn items(location: &str) -> laravel::Result<Vec<Item>> {
    let saved: Option<Value> = db::query!("SELECT items FROM menus WHERE location = {location}")
        .scalar()
        .await?;

    match saved {
        Some(items) => Ok(serde_json::from_value(items).unwrap_or_default()),
        None => default_items(location).await,
    }
}

pub async fn save(location: &str, items: &[Item]) -> laravel::Result<()> {
    let items = serde_json::to_value(items)?;
    db::query!(
        "INSERT INTO menus (location, items) VALUES ({location}, {items})
         ON CONFLICT (location) DO UPDATE SET items = EXCLUDED.items, updated_at = now()"
    )
    .insert()
    .await?;

    Ok(())
}

/// Both menus, ready to show: hidden groups, unpublished pages and empty headings are left out.
pub async fn menus() -> laravel::Result<Value> {
    let targets = Targets::load().await?;
    let features = crate::support::features::get().await?;
    let mut menus = serde_json::Map::new();
    for location in LOCATIONS {
        let mut links = resolve(&items(location).await?, &targets, &i18n::current());
        without_hidden(&mut links, &features);
        menus.insert(location.into(), serde_json::to_value(links)?);
    }

    Ok(Value::Object(menus))
}

/// Takes out links to switched-off features, and headings left with nothing under them.
fn without_hidden(links: &mut Vec<Link>, features: &crate::support::features::Features) {
    links.retain_mut(|link| {
        without_hidden(&mut link.children, features);
        match &link.url {
            Some(url) => !features.hides(url),
            None => !link.children.is_empty(),
        }
    });
}

/// The pages and product groups menu items can point to, in the visitor's language.
struct Targets {
    pages: Vec<PageTarget>,
    groups: Vec<catalog::Group>,
}

#[derive(db::FromRow)]
struct PageTarget {
    id: i64,
    slug: String,
    title: String,
    is_home: bool,
    #[db(json)]
    translations: Value,
}

impl Targets {
    async fn load() -> laravel::Result<Self> {
        let pages: Vec<PageTarget> =
            db::query!("SELECT id, slug, title, is_home, translations FROM pages WHERE published")
                .select_as()
                .await?;

        Ok(Self {
            pages,
            groups: catalog::visible_groups().await?,
        })
    }
}

fn resolve(items: &[Item], targets: &Targets, locale: &str) -> Vec<Link> {
    items
        .iter()
        .filter_map(|item| {
            let children = resolve(&item.children, targets, locale);
            let custom = item
                .labels
                .get(locale)
                .or(item.label.as_ref())
                .filter(|label| !label.trim().is_empty())
                .cloned();
            let (name, url) = match item.kind.as_str() {
                "page" => {
                    let page = targets.pages.iter().find(|page| Some(page.id) == item.page_id)?;
                    let mut title = page.title.clone();
                    Version::of(&page.translations, locale).set(&mut title, "title");
                    let url = if page.is_home {
                        "/".to_owned()
                    } else {
                        format!("/{}", page.slug)
                    };
                    (title, Some(url))
                }
                "group" => {
                    let group = targets.groups.iter().find(|group| Some(group.id) == item.group_id)?;
                    (group.name.clone(), Some(group.url()))
                }
                "link" => (String::new(), Some(item.url.clone()?)),
                // A heading with nothing under it would be a dead label.
                "heading" if !children.is_empty() => (String::new(), None),
                _ => return None,
            };
            let label = custom.unwrap_or(name);
            (!label.is_empty()).then_some(Link {
                label,
                url,
                new_tab: item.new_tab,
                children,
            })
        })
        .collect()
}

/// Checks items posted by the menu editor: known kinds, safe URLs, labels where needed, one level of submenus.
pub fn clean(items: &[Value], nested: bool) -> laravel::Result<Vec<Item>> {
    if items.len() > MAX_ITEMS {
        invalid!(items => i18n::t_with("A menu can hold at most :count items per level.", &[("count", &MAX_ITEMS)]));
    }

    let mut cleaned = Vec::with_capacity(items.len());
    for value in items {
        let Ok(item) = serde_json::from_value::<Item>(value.clone()) else {
            invalid!(items => i18n::t("The menu contains an item that can't be read."));
        };
        let label = trimmed(item.label.as_deref());
        let needs_label = matches!(item.kind.as_str(), "link" | "heading");
        if needs_label && label.is_none() {
            invalid!(items => i18n::t("Give every custom link and heading a label."));
        }

        let mut kept = Item {
            id: Some(item.id.trim())
                .filter(|id| !id.is_empty() && id.len() <= 64)
                .map_or_else(|| laravel::str::random(12), str::to_owned),
            kind: item.kind.clone(),
            label,
            labels: item
                .labels
                .iter()
                .filter(|(code, _)| i18n::exists(code))
                .filter_map(|(code, label)| trimmed(Some(label)).map(|label| (code.clone(), label)))
                .collect(),
            new_tab: item.new_tab,
            ..Item::default()
        };
        match item.kind.as_str() {
            "page" => kept.page_id = Some(item.page_id.or_abort_invalid()?),
            "group" => kept.group_id = Some(item.group_id.or_abort_invalid()?),
            "link" => {
                let Some(url) = item.url.as_deref().and_then(safe_url) else {
                    invalid!(items => i18n::t_with(
                        "\":label\" needs a web address starting with https://, /, mailto: or tel:.",
                        &[("label", &kept.label.as_deref().unwrap_or_default())],
                    ));
                };
                kept.url = Some(url);
            }
            "heading" if nested => {
                invalid!(items => i18n::t("Dropdown headings only work at the top level of a menu."));
            }
            "heading" => kept.new_tab = false,
            _ => invalid!(items => i18n::t("The menu contains an unknown kind of item.")),
        }
        if !nested {
            let children: Vec<Value> = item
                .children
                .iter()
                .map(serde_json::to_value)
                .collect::<Result<_, _>>()?;
            kept.children = clean(&children, true)?;
        }

        cleaned.push(kept);
    }

    Ok(cleaned)
}

trait PickedTarget {
    fn or_abort_invalid(self) -> laravel::Result<i64>;
}

impl PickedTarget for Option<i64> {
    fn or_abort_invalid(self) -> laravel::Result<i64> {
        match self {
            Some(id) => Ok(id),
            None => invalid!(items => i18n::t("Choose a page or product group for every item.")),
        }
    }
}

fn trimmed(text: Option<&str>) -> Option<String> {
    text.map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| text.chars().take(MAX_LABEL).collect())
}

/// The menus a site has before an admin edits them: product groups, domains and the pages marked for each.
pub async fn default_items(location: &str) -> laravel::Result<Vec<Item>> {
    let groups = catalog::visible_groups().await?;
    let flagged: Vec<(i64,)> = if location == "header" {
        db::query!("SELECT id FROM pages WHERE published AND show_in_header AND NOT is_home ORDER BY sort, title")
            .select_as()
            .await?
    } else {
        db::query!("SELECT id FROM pages WHERE published AND show_in_footer AND NOT is_home ORDER BY sort, title")
            .select_as()
            .await?
    };
    let group_items = || groups.iter().map(|group| item("group", Some(group.id), None, None));
    let page_items = || flagged.iter().map(|(id,)| item("page", Some(*id), None, None));

    Ok(if location == "header" {
        group_items()
            .chain([item("link", None, Some("/domains"), Some(tk("Domains")))])
            .chain(page_items())
            .chain([item("link", None, Some("/help"), Some(tk("Help")))])
            .collect()
    } else {
        let mut hosting = item("heading", None, None, Some(tk("Hosting")));
        hosting.children = group_items()
            .chain([item("link", None, Some("/domains"), Some(tk("Domain names")))])
            .collect();
        let mut company = item("heading", None, None, Some(tk("Company")));
        company.children = page_items()
            .chain([
                item("link", None, Some("/announcements"), Some(tk("Announcements"))),
                item("link", None, Some("/help"), Some(tk("Help centre"))),
            ])
            .collect();
        vec![hosting, company]
    })
}

/// A default item; built-in labels come with every installed language's translation.
fn item(kind: &str, target: Option<i64>, url: Option<&str>, label: Option<&str>) -> Item {
    Item {
        id: laravel::str::random(12),
        kind: kind.into(),
        page_id: target.filter(|_| kind == "page"),
        group_id: target.filter(|_| kind == "group"),
        url: url.map(str::to_owned),
        label: label.map(str::to_owned),
        labels: label
            .map(|label| {
                i18n::languages()
                    .into_iter()
                    .filter(|language| language.code != "en")
                    .map(|language| (language.code.clone(), i18n::translate(&language.code, label)))
                    .collect()
            })
            .unwrap_or_default(),
        ..Item::default()
    }
}
