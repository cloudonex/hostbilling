use laravel::db::{self, Transaction};

/// Per-language versions of admin-written content: `{"es": {"name": "…"}, "ar": {…}}`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        r#"
ALTER TABLE products ADD COLUMN translations JSONB NOT NULL DEFAULT '{{}}';
ALTER TABLE product_groups ADD COLUMN translations JSONB NOT NULL DEFAULT '{{}}';
ALTER TABLE pages ADD COLUMN translations JSONB NOT NULL DEFAULT '{{}}';
ALTER TABLE announcements ADD COLUMN translations JSONB NOT NULL DEFAULT '{{}}';
"#
    )
    .unprepared()
    .await?;

    Ok(())
}
