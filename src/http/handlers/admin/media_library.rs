use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use super::media::{self, MediaFilters, PER_PAGE};
use crate::actions::media as files;
use crate::support::keys;

/// The library as JSON for the file picker in the page editor and product form.
pub async fn index(Query(filters): Query<MediaFilters>) -> laravel::Result<Json<serde_json::Value>> {
    let (items, total) = media::search(&filters).await?;
    let settings = files::uploads();

    Ok(Json(json!({
        "items": items,
        "has_more": filters.page * PER_PAGE < total,
        "max_megabytes": settings.max_megabytes,
    })))
}

/// Where a file is still used, shown before deleting it.
pub async fn show(Params(key): Params<Uuid>) -> laravel::Result<Json<serde_json::Value>> {
    let id = keys::media(key).await?;
    let file = files::find(id).await?.or_abort(404)?;
    let used = files::usage(&file).await?;

    Ok(Json(json!({ "media": file, "used": used })))
}
