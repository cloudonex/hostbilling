use laravel::db::{self, Transaction};

/// The site's header and footer menus; see `support::navigation`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE menus (
            location VARCHAR(20) PRIMARY KEY,
            items JSONB NOT NULL,
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )"
    )
    .unprepared()
    .await?;

    Ok(())
}
