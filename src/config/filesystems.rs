use laravel::config::filesystems::{Filesystems, S3Disk};
use laravel::config::{self, Env};

/// The built-in `local`, `public` and `s3` disks, plus `s3_private`: a second bucket with the same
/// credentials for paid downloads, so they can stay private while `s3` serves public media.
#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    if let Some(bucket) = env
        .get::<String>("AWS_PRIVATE_BUCKET")
        .filter(|bucket| !bucket.is_empty())
    {
        let region = env
            .get::<String>("AWS_DEFAULT_REGION")
            .unwrap_or_else(|| "us-east-1".into());
        let mut disk = S3Disk::new(bucket, region);

        if let Some(endpoint) = env.get::<String>("AWS_ENDPOINT").filter(|value| !value.is_empty()) {
            disk = disk.endpoint(endpoint);
        }
        if env.get::<bool>("AWS_USE_PATH_STYLE_ENDPOINT").unwrap_or(false) {
            disk = disk.path_style();
        }
        if let (Some(key), Some(secret)) = (
            env.get::<String>("AWS_ACCESS_KEY_ID").filter(|value| !value.is_empty()),
            env.get::<String>("AWS_SECRET_ACCESS_KEY")
                .filter(|value| !value.is_empty()),
        ) {
            disk = disk.credentials(key, secret);
        }

        filesystems.add_disk("s3_private", disk);
    }

    filesystems
}
