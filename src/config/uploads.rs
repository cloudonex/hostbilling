use laravel::config::Section;

/// Where uploads live. Each value names a disk: `public`/`local` on this server, or `s3`/`s3_private` for a bucket.
#[derive(Debug, Clone, Section)]
pub struct Uploads {
    /// Images and files shown on the website: logos, page images, PDFs.
    #[env("MEDIA_DISK", default = "public")]
    pub media_disk: String,
    /// Files customers download after buying. Never served publicly.
    #[env("DOWNLOADS_DISK", default = "local")]
    pub downloads_disk: String,
    /// The largest file staff may upload, in megabytes (at most 2048).
    #[env("UPLOAD_MAX_MB", default = 100)]
    pub max_megabytes: u64,
}
