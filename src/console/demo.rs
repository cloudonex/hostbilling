use std::process::Command;

use laravel::console::{Console, command};

use crate::config::demo;

/// Wipe the shared demo and seed it again. Only runs when DEMO_MODE is on...
#[command("demo:reset")]
async fn demo_reset(console: &mut Console) -> laravel::Result<()> {
    if !demo::enabled() {
        console.error("demo:reset only runs when DEMO_MODE=true: it deletes all data.");
        return Ok(());
    }

    // The migrations insert rows of their own (roles, ticket departments), so rebuild rather than empty the tables.
    let app = std::env::current_exe()?;
    for args in [&["migrate:fresh", "--force"][..], &["db:seed", "demo", "--force"]] {
        let status = Command::new(&app).args(args).status()?;
        if !status.success() {
            console.error(format!("{} failed.", args.join(" ")));
            return Err(laravel::abort_with(500, "The demo reset failed."));
        }
    }
    console.line("The demo is fresh again.");

    Ok(())
}
