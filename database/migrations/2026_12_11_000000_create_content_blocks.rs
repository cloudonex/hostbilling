use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        r#"
ALTER TABLE pages
    ADD COLUMN blocks JSONB NOT NULL DEFAULT '[]',
    ADD COLUMN seo_title VARCHAR(255),
    ADD COLUMN is_home BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN show_in_header BOOLEAN NOT NULL DEFAULT FALSE;

UPDATE pages SET blocks = jsonb_build_array(jsonb_build_object(
    'id', md5(random()::text),
    'type', 'rich_text',
    'data', jsonb_build_object('width', 'narrow', 'html',
        '<p>' || replace(replace(replace(replace(replace(body, '&', '&amp;'), '<', '&lt;'), '>', '&gt;'), E'\n\n', '</p><p>'), E'\n', '<br>') || '</p>')
))
WHERE body <> '';

ALTER TABLE pages DROP COLUMN body;

CREATE UNIQUE INDEX pages_single_home ON pages (is_home) WHERE is_home;

UPDATE announcements SET body =
    '<p>' || replace(replace(replace(replace(replace(body, '&', '&amp;'), '<', '&lt;'), '>', '&gt;'), E'\n\n', '</p><p>'), E'\n', '<br>') || '</p>'
WHERE body <> '' AND body NOT LIKE '<%';

CREATE TABLE media (
    id BIGSERIAL PRIMARY KEY,
    path VARCHAR(255) NOT NULL,
    url VARCHAR(500) NOT NULL,
    name VARCHAR(255) NOT NULL,
    mime VARCHAR(100),
    size BIGINT NOT NULL DEFAULT 0,
    uploaded_by BIGINT REFERENCES users (id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
"#
    )
    .unprepared()
    .await?;

    Ok(())
}
