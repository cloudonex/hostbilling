use laravel::config::Section;

/// First-run setup. While no administrator exists, `/setup/{SETUP_TOKEN}` lets whoever holds the token create one.
#[derive(Debug, Clone, Section)]
pub struct Setup {
    #[env("SETUP_TOKEN")]
    pub token: Option<String>,
}
