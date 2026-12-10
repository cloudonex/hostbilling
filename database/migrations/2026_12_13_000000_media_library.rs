use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        r#"
ALTER TABLE media
    ADD COLUMN disk VARCHAR(40) NOT NULL DEFAULT 'public',
    ADD COLUMN private BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN alt VARCHAR(255);
CREATE INDEX media_created_at_index ON media (created_at DESC);

ALTER TABLE products
    ADD COLUMN download_media_id BIGINT REFERENCES media (id) ON DELETE SET NULL;
"#
    )
    .unprepared()
    .await?;

    Ok(())
}
