use laravel::console::{Console, command};

use crate::actions::tickets;

/// Close tickets staff answered when the client hasn't replied within the support settings' days.
#[command("tickets:close-inactive")]
async fn close_inactive(console: &mut Console) -> laravel::Result<()> {
    let closed = tickets::close_inactive().await?;
    console.line(format!("{closed} inactive ticket(s) closed."));

    Ok(())
}
