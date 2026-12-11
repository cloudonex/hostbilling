use laravel::mail::{self, Attachment, Mailable, Message};
use laravel::view::{Html, data, view};
use serde::Serialize;

use crate::support::{branding, settings};

/// The company's look, as the email template draws it.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Brand {
    pub name: String,
    pub logo: Option<String>,
    pub show_name: bool,
    pub color: String,
    pub light: String,
    pub button_text: String,
    pub tagline: String,
    pub address: String,
}

impl Brand {
    pub async fn current() -> laravel::Result<Self> {
        let settings = settings::get().await?;
        let branding = branding::get().await?;
        let palette = branding::palette(&branding.primary_color).unwrap_or_default();
        let shade = |wanted: u16| {
            palette
                .iter()
                .find(|(shade, _)| *shade == wanted)
                .map(|(_, hex)| hex.clone())
        };
        let readable_on_white = branding::contrast_with_white(&branding.primary_color).unwrap_or(21.0) >= 3.0;

        Ok(Self {
            name: settings.company_name,
            logo: branding::public_url(&branding.logo)
                .map(|logo| if logo.starts_with('/') { url(&logo) } else { logo }),
            show_name: branding.show_name || branding.logo.is_none(),
            color: shade(600).unwrap_or_else(|| branding::DEFAULT_COLOR.into()),
            light: shade(50).unwrap_or_else(|| "#f6f2fe".into()),
            button_text: if readable_on_white { "#ffffff" } else { "#14112b" }.into(),
            tagline: branding.tagline,
            address: settings.company_address,
        })
    }
}

/// A paragraph of a notice: plain text, or markdown rendered to safe HTML for the HTML part.
#[derive(Serialize)]
pub struct Line {
    pub text: String,
    pub html: Option<String>,
}

/// One email layout for every billing notice: a heading, paragraphs, an optional details panel and button.
pub struct Notice {
    pub subject: String,
    /// `rtl` when the email is written in a right-to-left language.
    pub dir: &'static str,
    pub heading: String,
    pub lines: Vec<Line>,
    pub details: Vec<(String, String)>,
    pub action: Option<(String, String)>,
    pub attachments: Vec<Attachment>,
    pub brand: Brand,
}

impl Notice {
    pub fn new(subject: impl Into<String>) -> Self {
        let subject = subject.into();

        Self {
            heading: subject.clone(),
            subject,
            // Notices are built in the recipient's language (see `i18n::using`), so this is theirs.
            dir: crate::support::i18n::direction(&crate::support::i18n::current()),
            lines: Vec::new(),
            details: Vec::new(),
            action: None,
            attachments: Vec::new(),
            brand: Brand::default(),
        }
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.lines.push(Line {
            text: line.into(),
            html: None,
        });
        self
    }

    /// A paragraph written in the markdown editor, such as a product's welcome text.
    pub fn markdown(mut self, markdown: &str) -> Self {
        if !markdown.trim().is_empty() {
            self.lines.push(Line {
                text: crate::support::markdown::to_text(markdown),
                html: Some(crate::support::markdown::to_html(markdown)),
            });
        }
        self
    }

    pub fn detail(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.details.push((label.into(), value.into()));
        self
    }

    pub fn action(mut self, label: impl Into<String>, url: impl Into<String>) -> Self {
        self.action = Some((label.into(), url.into()));
        self
    }

    pub fn attach(mut self, attachment: Option<Attachment>) -> Self {
        self.attachments.extend(attachment);
        self
    }

    pub async fn send_to(mut self, email: &str) -> laravel::Result<()> {
        self.brand = Brand::current().await?;
        mail::to(email).queue(self).await?;

        Ok(())
    }
}

impl Mailable for Notice {
    fn build(&self) -> laravel::Result<Message> {
        let (action_label, action_url) = self.action.clone().unzip();

        // Plain lines are escaped; markdown lines were sanitized by `markdown::to_html`.
        let body: String = self
            .lines
            .iter()
            .map(|line| match &line.html {
                Some(html) => format!("<div class=\"markdown\">{html}</div>"),
                None => format!("<p>{}</p>", escape(&line.text)),
            })
            .collect();

        let message = self
            .attachments
            .iter()
            .fold(Message::new(), |message, attachment| message.attach(attachment.clone()));

        Ok(message.subject(&self.subject).view(
            view(
                "mail.notice",
                data! {
                    heading => &self.heading,
                    lines => &self.lines,
                    details => &self.details,
                    action_label => action_label,
                    action_url => action_url,
                    brand => &self.brand,
                    dir => self.dir,
                    home_url => url("/"),
                },
            )
            .with_html("body", Html::raw(body)),
        ))
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn url(path: &str) -> String {
    format!("{}{}", laravel::config().app.url.trim_end_matches('/'), path)
}

pub fn money(cents: i64, symbol: &str) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.abs();

    format!("{sign}{symbol}{}.{:02}", group_thousands(cents / 100), cents % 100)
}

fn group_thousands(value: i64) -> String {
    let digits = value.to_string();
    let mut grouped = String::new();

    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }

    grouped
}
