use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::invalid;

use crate::actions::media;
use crate::models::User;
use crate::support::branding::{self, Branding, FONTS, Socials};
use crate::support::i18n;
use crate::support::settings;

pub async fn edit() -> laravel::Result<Page> {
    let saved = branding::get().await?;
    let company_name = settings::get().await?.company_name;
    let fonts = FONTS;

    Ok(inertia::render("Admin/Branding", props! { saved, company_name, fonts }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct BrandingForm {
    #[validate(required, max_length(120))]
    pub company_name: String,
    #[validate(image, max_kilobytes(2048))]
    pub logo: Option<UploadedFile>,
    #[validate(image, max_kilobytes(2048))]
    pub logo_dark: Option<UploadedFile>,
    #[validate(image, max_kilobytes(512))]
    pub favicon: Option<UploadedFile>,
    /// Library files chosen instead of an upload, by URL.
    #[validate(max_length(500))]
    pub picked_logo: Option<String>,
    #[validate(max_length(500))]
    pub picked_logo_dark: Option<String>,
    #[validate(max_length(500))]
    pub picked_favicon: Option<String>,
    #[serde(default)]
    pub remove: Vec<String>,
    pub show_name: bool,
    #[validate(required)]
    pub primary_color: String,
    #[validate(required, max_length(60))]
    pub heading_font: String,
    #[validate(required, max_length(60))]
    pub body_font: String,
    #[validate(required, one_of("sharp", "rounded", "pill"))]
    pub radius: String,
    #[validate(max_length(255))]
    pub tagline: Option<String>,
    #[validate(max_length(160))]
    pub announcement_text: Option<String>,
    #[validate(max_length(255))]
    pub announcement_url: Option<String>,
    #[serde(default)]
    pub socials: SocialLinks,
}

/// Blank links are left out of a multipart form, so every one is optional here.
#[derive(Debug, Default, serde::Deserialize, laravel::validation::Validate)]
#[serde(default)]
pub struct SocialLinks {
    #[validate(max_length(255))]
    pub facebook: Option<String>,
    #[validate(max_length(255))]
    pub x: Option<String>,
    #[validate(max_length(255))]
    pub instagram: Option<String>,
    #[validate(max_length(255))]
    pub linkedin: Option<String>,
    #[validate(max_length(255))]
    pub youtube: Option<String>,
}

pub async fn update(user: Authenticated<User>, Valid(form): Valid<BrandingForm>) -> laravel::Result<Redirect> {
    let user_id = Some(user.id as i64);
    let primary_color = form.primary_color.trim().to_lowercase();
    if !branding::is_hex_color(&primary_color) {
        invalid!(primary_color => i18n::t("Use a hex colour such as #6420f5."));
    }
    if !FONTS.contains(&form.heading_font.as_str()) {
        invalid!(heading_font => i18n::t("Choose one of the listed fonts."));
    }
    if !FONTS.contains(&form.body_font.as_str()) {
        invalid!(body_font => i18n::t("Choose one of the listed fonts."));
    }
    let announcement_url = form.announcement_url.as_deref().unwrap_or_default();
    if !announcement_url.is_empty() && crate::support::blocks::safe_url(announcement_url).is_none() {
        invalid!(announcement_url => i18n::t("Use a link starting with https:// or /."));
    }

    let current = branding::get().await?;
    let branding = Branding {
        logo: replace(current.logo, form.logo.as_ref(), &form, "logo", user_id).await?,
        logo_dark: replace(current.logo_dark, form.logo_dark.as_ref(), &form, "logo_dark", user_id).await?,
        favicon: replace(current.favicon, form.favicon.as_ref(), &form, "favicon", user_id).await?,
        show_name: form.show_name,
        primary_color,
        heading_font: form.heading_font,
        body_font: form.body_font,
        radius: form.radius,
        tagline: form.tagline.unwrap_or_default(),
        announcement_text: form.announcement_text.unwrap_or_default(),
        announcement_url: announcement_url.to_owned(),
        socials: Socials {
            facebook: social(form.socials.facebook),
            x: social(form.socials.x),
            instagram: social(form.socials.instagram),
            linkedin: social(form.socials.linkedin),
            youtube: social(form.socials.youtube),
        },
    };
    branding::put(&branding).await?;

    let mut settings = settings::get().await?;
    settings.company_name = form.company_name;
    settings::put(&settings).await?;

    inertia::flash("success", i18n::t("Branding saved."))?;

    Ok(Redirect::to("/admin/branding"))
}

/// The new value for an image slot: an upload (added to the media library), a library file, removal, or no change.
/// Values are URLs; older values are paths on the public disk, which are deleted when replaced.
async fn replace(
    current: Option<String>,
    upload: Option<&UploadedFile>,
    form: &BrandingForm,
    slot: &str,
    user_id: Option<i64>,
) -> laravel::Result<Option<String>> {
    let picked = match slot {
        "logo" => form.picked_logo.as_deref(),
        "logo_dark" => form.picked_logo_dark.as_deref(),
        _ => form.picked_favicon.as_deref(),
    }
    .and_then(crate::support::blocks::safe_url);
    let remove = form.remove.iter().any(|item| item == slot);

    if upload.is_none() && picked.is_none() && !remove {
        return Ok(current);
    }
    if let Some(path) = current.as_deref().filter(|path| branding::is_legacy_path(path)) {
        storage::disk("public")?.delete(path).await?;
    }
    if let Some(file) = upload {
        if let Err(message) = media::check(file, false) {
            invalid!(logo => message);
        }
        return Ok(Some(media::store(file, false, user_id).await?.url));
    }

    Ok(picked)
}

fn social(url: Option<String>) -> String {
    let url = url.unwrap_or_default();
    let url = url.trim();

    if url.starts_with("https://") || url.starts_with("http://") {
        url.to_owned()
    } else {
        String::new()
    }
}
