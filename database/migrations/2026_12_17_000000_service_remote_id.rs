use laravel::db::{self, Transaction};

/// The id a provisioning module's own system gave the account, such as an Aeflow application's id.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "ALTER TABLE services ADD COLUMN remote_id VARCHAR(100)")
        .unprepared()
        .await?;

    Ok(())
}
