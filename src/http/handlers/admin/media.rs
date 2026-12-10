use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::media::{self, Media};
use crate::models::User;
use crate::support::{i18n, keys};

#[laravel::query]
pub struct MediaFilters {
    pub q: Option<String>,
    /// `images`, `files` or `private`.
    pub kind: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: i64,
}

pub const PER_PAGE: i64 = 48;

/// One page of the library, newest first.
pub async fn search(filters: &MediaFilters) -> laravel::Result<(Vec<Media>, i64)> {
    let search = filters
        .q
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(|q| format!("%{q}%"));
    let kind = filters
        .kind
        .clone()
        .filter(|kind| ["images", "files", "private"].contains(&kind.as_str()));
    let offset = (filters.page - 1) * PER_PAGE;

    let items = db::query!(
        "SELECT id, uuid, path, url, name, mime, size, disk, private, alt, created_at FROM media
         WHERE ({search}::text IS NULL OR name ILIKE {search} OR alt ILIKE {search})
           AND ({kind}::text IS NULL
             OR ({kind} = 'images' AND NOT private AND mime LIKE 'image/%')
             OR ({kind} = 'files' AND NOT private AND (mime IS NULL OR mime NOT LIKE 'image/%'))
             OR ({kind} = 'private' AND private))
         ORDER BY created_at DESC, id DESC LIMIT {PER_PAGE} OFFSET {offset}"
    )
    .select_as::<Media>()
    .await?;
    let total: i64 = db::query!(
        "SELECT COUNT(*) FROM media
         WHERE ({search}::text IS NULL OR name ILIKE {search} OR alt ILIKE {search})
           AND ({kind}::text IS NULL
             OR ({kind} = 'images' AND NOT private AND mime LIKE 'image/%')
             OR ({kind} = 'files' AND NOT private AND (mime IS NULL OR mime NOT LIKE 'image/%'))
             OR ({kind} = 'private' AND private))"
    )
    .scalar()
    .await?
    .unwrap_or(0);

    Ok((items, total))
}

pub async fn index(Query(filters): Query<MediaFilters>) -> laravel::Result<Page> {
    let (items, total) = search(&filters).await?;
    let meta = json!({
        "q": filters.q, "kind": filters.kind, "page": filters.page, "per_page": PER_PAGE, "total": total,
        "pages": ((total + PER_PAGE - 1) / PER_PAGE).max(1),
    });
    let settings = media::uploads();
    let storage = json!({
        "media_disk": settings.media_disk,
        "downloads_disk": settings.downloads_disk,
        "max_megabytes": settings.max_megabytes,
    });

    Ok(inertia::render("Admin/Media", props! { items, meta, storage }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UploadMedia {
    #[validate(required, file)]
    pub file: UploadedFile,
    /// Private files are for paid downloads and are never published.
    pub private: Option<bool>,
}

/// Stores a file in the library and answers with it, for the library page, the editor and pickers.
pub async fn store(user: Authenticated<User>, Valid(form): Valid<UploadMedia>) -> laravel::Result<Json<Media>> {
    let private = form.private.unwrap_or(false);
    if let Err(message) = media::check(&form.file, private) {
        invalid!(file => message);
    }

    let media = media::store(&form.file, private, Some(user.id as i64)).await?;

    Ok(Json(media))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMedia {
    #[validate(required, max_length(200))]
    pub name: String,
    #[validate(max_length(255))]
    pub alt: Option<String>,
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<UpdateMedia>) -> laravel::Result<Redirect> {
    let id = keys::media(key).await?;
    media::find(id).await?.or_abort(404)?;

    db::query!("UPDATE media SET name = {form.name}, alt = {form.alt} WHERE id = {id}")
        .update()
        .await?;
    inertia::flash("success", i18n::t("File details saved."))?;

    Ok(Redirect::back())
}

#[laravel::query]
pub struct DeleteMedia {
    /// Staff confirmed deleting a file that is still in use.
    #[default = false]
    pub force: bool,
}

pub async fn destroy(Params(key): Params<Uuid>, Query(form): Query<DeleteMedia>) -> laravel::Result<Redirect> {
    let id = keys::media(key).await?;
    let file = media::find(id).await?.or_abort(404)?;
    let used = media::usage(&file).await?;

    if !used.is_empty() && !form.force {
        inertia::flash(
            "error",
            i18n::t_with(
                ":name is still used (:places). Delete it anyway from its details.",
                &[("name", &file.name), ("places", &used.join(", "))],
            ),
        )?;
        return Ok(Redirect::back());
    }

    media::delete(&file).await?;
    inertia::flash("success", i18n::t_with(":name deleted.", &[("name", &file.name)]))?;

    Ok(Redirect::back())
}
