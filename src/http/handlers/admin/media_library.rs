use laravel::prelude::*;
use serde_json::json;

use super::media::{self, MediaFilters, PER_PAGE};
use crate::actions::media as files;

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
pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<serde_json::Value>> {
    let file = files::find(id).await?.or_abort(404)?;
    let used = files::usage(&file).await?;

    Ok(Json(json!({ "media": file, "used": used })))
}
