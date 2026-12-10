//! The media library: files staff upload for the website (public) and for customers who paid (private).

use laravel::db;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::storage::{self, Disk};
use laravel::str::Uuid;
use laravel::time::ToSpan;
use serde::Serialize;

use crate::config::uploads::Uploads;
use crate::support::i18n;

#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Media {
    pub id: i64,
    pub uuid: Uuid,
    #[serde(skip)]
    pub path: String,
    /// Public address; empty for private files, which are only reachable through a signed download.
    pub url: String,
    pub name: String,
    pub mime: Option<String>,
    pub size: i64,
    pub disk: String,
    pub private: bool,
    pub alt: Option<String>,
    pub created_at: laravel::time::Timestamp,
}

/// File types that may be published on the website. Scriptable formats (SVG, HTML) never are, since
/// they would run on this site's origin.
const PUBLIC_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "pdf", "mp4", "webm", "mp3", "zip",
];

/// The most `UPLOAD_MAX_MB` may allow.
pub const MAX_UPLOAD_MB: u64 = 2048;

pub fn uploads() -> Uploads {
    laravel::config().section::<Uploads>().clone()
}

pub fn is_image(mime: Option<&str>) -> bool {
    mime.is_some_and(|mime| mime.starts_with("image/"))
}

/// Checks an upload against the size limit and, for public files, the safe-type list.
pub fn check(file: &UploadedFile, private: bool) -> Result<(), String> {
    let limit = uploads().max_megabytes.clamp(1, MAX_UPLOAD_MB);
    if file.size() > limit * 1024 * 1024 {
        return Err(i18n::t_with("Files can be at most :limit MB.", &[("limit", &limit)]));
    }
    if file.size() == 0 {
        return Err(i18n::t("That file is empty."));
    }
    if !private
        && !file
            .extension()
            .is_some_and(|extension| PUBLIC_EXTENSIONS.contains(&extension))
    {
        return Err(i18n::t(
            "Only images, PDFs, MP4/WebM video, MP3 audio and ZIP files can be published. Mark it private to sell it as a download.",
        ));
    }

    Ok(())
}

/// Stores an upload on the media or downloads disk and records it in the library.
pub async fn store(file: &UploadedFile, private: bool, user_id: Option<i64>) -> laravel::Result<Media> {
    let settings = uploads();
    let disk_name = if private {
        settings.downloads_disk
    } else {
        settings.media_disk
    };
    let today = laravel::time::today();
    let directory = format!(
        "{}/{}/{:02}",
        if private { "downloads" } else { "media" },
        today.year(),
        today.month()
    );
    let path = file.store(directory).disk(disk_name.as_str()).await?;
    let url = if private {
        String::new()
    } else {
        public_url(&disk_name, &path).await?
    };
    let name = clean_name(file.client_name());
    let mime = file.content_type().or(file.client_content_type()).map(str::to_owned);
    let size = file.size() as i64;

    db::query!(
        "INSERT INTO media (path, url, name, mime, size, uploaded_by, disk, private)
         VALUES ({path}, {url}, {name}, {mime}, {size}, {user_id}, {disk_name}, {private})
         RETURNING id, uuid, path, url, name, mime, size, disk, private, alt, created_at"
    )
    .select_one_as::<Media>()
    .await?
    .ok_or_else(|| laravel::Error::msg("media insert"))
}

/// Local public files keep a site-relative `/storage/...` address so they survive a domain change.
async fn public_url(disk_name: &str, path: &str) -> laravel::Result<String> {
    if disk_name == "public" {
        return Ok(format!("/storage/{path}"));
    }

    disk(disk_name)?.url(path).await
}

fn disk(name: &str) -> laravel::Result<Disk> {
    storage::disk(name)
}

pub fn clean_name(name: &str) -> String {
    let name: String = name
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '/' | '\\' | '"'))
        .take(200)
        .collect();
    let name = name.trim();

    if name.is_empty() {
        "file".into()
    } else {
        name.to_owned()
    }
}

pub async fn find(id: i64) -> laravel::Result<Option<Media>> {
    db::query!(
        "SELECT id, uuid, path, url, name, mime, size, disk, private, alt, created_at FROM media WHERE id = {id}"
    )
    .select_one_as()
    .await
}

/// Removes the file and its library entry.
pub async fn delete(media: &Media) -> laravel::Result<()> {
    disk(&media.disk)?.delete(&media.path).await?;
    db::query!("DELETE FROM media WHERE id = {media.id}").delete().await?;

    Ok(())
}

/// What still points at a file, so staff are warned before deleting it.
pub async fn usage(media: &Media) -> laravel::Result<Vec<String>> {
    let mut used = Vec::new();

    let products: Vec<String> =
        db::query!("SELECT name FROM products WHERE download_media_id = {media.id} ORDER BY name")
            .select_as()
            .await?;
    used.extend(
        products
            .into_iter()
            .map(|name| i18n::t_with("download for :product", &[("product", &name)])),
    );

    if !media.url.is_empty() {
        let pattern = format!("%{}%", media.url);
        let pages: Vec<String> = db::query!("SELECT title FROM pages WHERE blocks::text LIKE {pattern} ORDER BY title")
            .select_as()
            .await?;
        used.extend(
            pages
                .into_iter()
                .map(|title| i18n::t_with("page \":title\"", &[("title", &title)])),
        );

        let branding: Option<bool> =
            db::query!("SELECT value::text LIKE {pattern} FROM settings WHERE key = 'branding'")
                .scalar()
                .await?;
        if branding == Some(true) {
            used.push(i18n::t("branding"));
        }
    }

    Ok(used)
}

/// Sends a customer their purchased file: a short-lived signed link on buckets, a streamed download on this server.
pub async fn download(media: &Media) -> laravel::Result<Response> {
    let disk = disk(&media.disk)?;

    // Buckets hand the browser a presigned link; files on this server stream with their original name.
    if !matches!(media.disk.as_str(), "local" | "public")
        && let Ok(url) = disk.temporary_url(&media.path, 10.minutes()).await
    {
        return Ok(Redirect::to(url).into_response());
    }

    Ok(disk.download(&media.path)?.name(media.name.clone()).into_response())
}
