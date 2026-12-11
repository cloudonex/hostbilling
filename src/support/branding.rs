//! The storefront's look: logos, favicon, theme colour and fonts.

use laravel::db;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const FONTS: &[&str] = &[
    "Inter",
    "Plus Jakarta Sans",
    "Manrope",
    "DM Sans",
    "Outfit",
    "Poppins",
    "Nunito Sans",
    "Space Grotesk",
    "Lora",
    "Merriweather",
];

const SERIF: &[&str] = &["Lora", "Merriweather"];

/// The Neutral theme: a near-black slate that suits any logo.
pub const DEFAULT_COLOR: &str = "#0f172a";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Branding {
    /// Paths on the public disk.
    pub logo: Option<String>,
    pub logo_dark: Option<String>,
    pub favicon: Option<String>,
    pub show_name: bool,
    pub primary_color: String,
    pub heading_font: String,
    pub body_font: String,
    pub radius: String,
    pub tagline: String,
    pub announcement_text: String,
    pub announcement_url: String,
    pub socials: Socials,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, laravel::validation::Validate)]
#[serde(default)]
pub struct Socials {
    #[validate(max_length(255))]
    pub facebook: String,
    #[validate(max_length(255))]
    pub x: String,
    #[validate(max_length(255))]
    pub instagram: String,
    #[validate(max_length(255))]
    pub linkedin: String,
    #[validate(max_length(255))]
    pub youtube: String,
}

impl Default for Branding {
    fn default() -> Self {
        Self {
            logo: None,
            logo_dark: None,
            favicon: None,
            show_name: true,
            primary_color: DEFAULT_COLOR.into(),
            heading_font: "Plus Jakarta Sans".into(),
            body_font: "Inter".into(),
            radius: "rounded".into(),
            tagline: "Fast, secure hosting with friendly 24/7 support. Launch your website in minutes.".into(),
            announcement_text: String::new(),
            announcement_url: String::new(),
            socials: Socials::default(),
        }
    }
}

pub async fn get() -> laravel::Result<Branding> {
    let value: Option<Value> = db::query!("SELECT value FROM settings WHERE key = 'branding'")
        .scalar()
        .await?;

    Ok(value
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default())
}

pub async fn put(branding: &Branding) -> laravel::Result<()> {
    let value = serde_json::to_value(branding)?;

    db::query!(
        "INSERT INTO settings (key, value) VALUES ('branding', {value})
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value"
    )
    .insert()
    .await?;

    Ok(())
}

/// Branding images are stored as URLs; values saved before the media library are public-disk paths.
pub fn public_url(value: &Option<String>) -> Option<String> {
    value.as_ref().map(|value| {
        if is_legacy_path(value) {
            format!("/storage/{value}")
        } else {
            value.clone()
        }
    })
}

pub fn is_legacy_path(value: &str) -> bool {
    !(value.starts_with('/') || value.starts_with("https://") || value.starts_with("http://"))
}

impl Branding {
    /// What every page needs to draw the brand: shared with Inertia and read by the root view.
    pub fn shared(&self) -> Value {
        let palette = palette(&self.primary_color).unwrap_or_else(|| palette(DEFAULT_COLOR).expect("default colour"));
        let css = palette
            .iter()
            .map(|(shade, hex)| format!("--color-brand-{shade}:{hex};"))
            .collect::<String>();
        let radius = match self.radius.as_str() {
            "sharp" => "0.25rem",
            "pill" => "1.25rem",
            _ => "0.75rem",
        };

        json!({
            "logo_url": public_url(&self.logo),
            "logo_dark_url": public_url(&self.logo_dark),
            "favicon_url": public_url(&self.favicon),
            "show_name": self.show_name,
            "primary_color": self.primary_color,
            "palette": palette.into_iter().collect::<std::collections::BTreeMap<_, _>>(),
            "heading_font": self.heading_font,
            "body_font": self.body_font,
            "radius": self.radius,
            "tagline": self.tagline,
            "announcement": { "text": self.announcement_text, "url": self.announcement_url },
            "socials": self.socials,
            "fonts_url": fonts_url(&self.heading_font, &self.body_font),
            "css": format!(
                "{css}--font-sans:{};--font-display:{};--radius-brand:{radius};",
                stack(&self.body_font),
                stack(&self.heading_font)
            ),
        })
    }
}

fn stack(font: &str) -> String {
    let fallback = if SERIF.contains(&font) {
        "Georgia, ui-serif, serif"
    } else {
        "ui-sans-serif, system-ui, sans-serif"
    };

    // Brand fonts rarely include Arabic letters; those fall through to Noto Sans Arabic (loaded for RTL pages).
    format!("'{font}', 'Noto Sans Arabic', {fallback}")
}

fn fonts_url(heading: &str, body: &str) -> String {
    let family = |font: &str, weights: &str| format!("{}:{weights}", font.to_lowercase().replace(' ', "-"));

    if heading == body {
        format!(
            "https://fonts.bunny.net/css?family={}",
            family(body, "400,500,600,700,800")
        )
    } else {
        format!(
            "https://fonts.bunny.net/css?family={}|{}",
            family(body, "400,500,600,700"),
            family(heading, "600,700,800")
        )
    }
}

pub fn is_hex_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Builds the 50–950 scale from the chosen colour, which becomes shade 600 (buttons and links).
pub fn palette(hex: &str) -> Option<Vec<(u16, String)>> {
    if !is_hex_color(hex) {
        return None;
    }

    let channel = |index: usize| u8::from_str_radix(&hex[index..index + 2], 16).ok().map(f64::from);
    let base = [channel(1)?, channel(3)?, channel(5)?];
    let mix = |target: f64, amount: f64| -> String {
        let [r, g, b] = base.map(|value| (value + (target - value) * amount).round() as u8);
        format!("#{r:02x}{g:02x}{b:02x}")
    };

    Some(vec![
        (50, mix(255.0, 0.94)),
        (100, mix(255.0, 0.88)),
        (200, mix(255.0, 0.75)),
        (300, mix(255.0, 0.55)),
        (400, mix(255.0, 0.32)),
        (500, mix(255.0, 0.14)),
        (600, hex.to_lowercase()),
        (700, mix(0.0, 0.15)),
        (800, mix(0.0, 0.3)),
        (900, mix(0.0, 0.45)),
        (950, mix(0.0, 0.62)),
    ])
}

/// Relative luminance per WCAG, for warning when white text on the colour would be hard to read.
pub fn contrast_with_white(hex: &str) -> Option<f64> {
    if !is_hex_color(hex) {
        return None;
    }
    let linear = |index: usize| {
        let value = f64::from(u8::from_str_radix(&hex[index..index + 2], 16).ok()?) / 255.0;
        Some(if value <= 0.03928 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        })
    };
    let luminance = 0.2126 * linear(1)? + 0.7152 * linear(3)? + 0.0722 * linear(5)?;

    Some(1.05 / (luminance + 0.05))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chosen_colour_is_shade_600() {
        let palette = palette("#0EA5E9").unwrap();

        assert_eq!(palette.len(), 11);
        assert!(palette.contains(&(600, "#0ea5e9".to_owned())));
        assert!(palette.contains(&(950, "#053f59".to_owned())));
    }

    #[test]
    fn invalid_colours_are_rejected() {
        assert!(palette("red").is_none());
        assert!(palette("#12345g").is_none());
    }

    #[test]
    fn contrast_is_measured_against_white() {
        assert!(contrast_with_white("#000000").unwrap() > 20.0);
        assert!(contrast_with_white("#ffff00").unwrap() < 1.2);
    }
}
