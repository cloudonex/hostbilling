use laravel::config::Section;

/// A shared public demo: anyone may sign in with the demo accounts, so risky actions are refused
/// and `demo:reset` puts the demo data back.
#[derive(Debug, Clone, Section)]
pub struct Demo {
    #[env("DEMO_MODE", default = false)]
    pub enabled: bool,
}

pub fn enabled() -> bool {
    laravel::config().section::<Demo>().enabled
}

/// The accounts the demo signs visitors in with; `demo:reset` creates them.
pub const ADMIN_EMAIL: &str = "admin@cloudonex.com";
pub const CLIENT_EMAIL: &str = "client@example.com";
pub const PASSWORD: &str = "demo1234";
