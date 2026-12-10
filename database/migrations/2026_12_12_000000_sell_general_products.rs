use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        r#"
ALTER TABLE products
    ADD COLUMN delivery VARCHAR(20) NOT NULL DEFAULT 'manual',
    ADD COLUMN delivery_note TEXT,
    ADD COLUMN download_url VARCHAR(500),
    ADD COLUMN allow_quantity BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN max_quantity INTEGER,
    ADD COLUMN custom_fields JSONB NOT NULL DEFAULT '[]';

ALTER TABLE product_groups
    ADD COLUMN storefront VARCHAR(20) NOT NULL DEFAULT 'hosting';

ALTER TABLE services
    ADD COLUMN quantity INTEGER NOT NULL DEFAULT 1,
    ADD COLUMN custom_fields JSONB NOT NULL DEFAULT '[]',
    ADD COLUMN license_key TEXT;

CREATE TABLE license_keys (
    id BIGSERIAL PRIMARY KEY,
    product_id BIGINT NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    license_key TEXT NOT NULL,
    fingerprint VARCHAR(64) NOT NULL,
    service_id BIGINT REFERENCES services(id) ON DELETE SET NULL,
    assigned_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (product_id, fingerprint)
);
CREATE INDEX license_keys_available_index ON license_keys (product_id) WHERE service_id IS NULL;
"#
    )
    .unprepared()
    .await?;

    Ok(())
}
