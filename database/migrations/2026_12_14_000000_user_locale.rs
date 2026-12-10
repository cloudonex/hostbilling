use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "ALTER TABLE users ADD COLUMN locale VARCHAR(12)")
        .unprepared()
        .await?;

    Ok(())
}
