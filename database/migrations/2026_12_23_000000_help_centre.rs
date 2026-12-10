use laravel::db::{self, Transaction};

/// The help centre: articles grouped into sections, sections into categories. Articles are written in markdown,
/// can be translated, and keep their own search text so the public search ranks titles above body matches.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE help_categories (
            id BIGSERIAL PRIMARY KEY,
            uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid(),
            slug VARCHAR(120) NOT NULL UNIQUE,
            name VARCHAR(120) NOT NULL,
            description VARCHAR(255),
            icon VARCHAR(40) NOT NULL DEFAULT 'book',
            sort INTEGER NOT NULL DEFAULT 0,
            translations JSONB NOT NULL DEFAULT '{{}}',
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
         );

         CREATE TABLE help_sections (
            id BIGSERIAL PRIMARY KEY,
            uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid(),
            category_id BIGINT NOT NULL REFERENCES help_categories (id) ON DELETE RESTRICT,
            name VARCHAR(120) NOT NULL,
            sort INTEGER NOT NULL DEFAULT 0,
            translations JSONB NOT NULL DEFAULT '{{}}',
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
         );
         CREATE INDEX help_sections_category ON help_sections (category_id, sort);

         CREATE TABLE help_articles (
            id BIGSERIAL PRIMARY KEY,
            uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid(),
            slug VARCHAR(160) NOT NULL UNIQUE,
            section_id BIGINT NOT NULL REFERENCES help_sections (id) ON DELETE RESTRICT,
            title VARCHAR(200) NOT NULL,
            body TEXT NOT NULL DEFAULT '',
            published BOOLEAN NOT NULL DEFAULT FALSE,
            promoted BOOLEAN NOT NULL DEFAULT FALSE,
            clients_only BOOLEAN NOT NULL DEFAULT FALSE,
            sort INTEGER NOT NULL DEFAULT 0,
            views BIGINT NOT NULL DEFAULT 0,
            helpful INTEGER NOT NULL DEFAULT 0,
            not_helpful INTEGER NOT NULL DEFAULT 0,
            author_id BIGINT REFERENCES users (id) ON DELETE SET NULL,
            translations JSONB NOT NULL DEFAULT '{{}}',
            search TSVECTOR GENERATED ALWAYS AS (
                setweight(to_tsvector('simple', title), 'A')
                || setweight(to_tsvector('simple', jsonb_path_query_array(translations, '$.*.title')), 'A')
                || setweight(to_tsvector('simple', body), 'B')
                || setweight(to_tsvector('simple', jsonb_path_query_array(translations, '$.*.body')), 'B')
            ) STORED,
            published_at TIMESTAMPTZ,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
         );
         CREATE INDEX help_articles_section ON help_articles (section_id, sort);
         CREATE INDEX help_articles_search ON help_articles USING GIN (search);

         CREATE TABLE help_article_votes (
            article_id BIGINT NOT NULL REFERENCES help_articles (id) ON DELETE CASCADE,
            voter VARCHAR(80) NOT NULL,
            helpful BOOLEAN NOT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            PRIMARY KEY (article_id, voter)
         );

         UPDATE roles SET permissions = permissions || '[\"help.manage\"]'::jsonb
         WHERE name = 'Support' AND NOT administrator;"
    )
    .unprepared()
    .await?;

    Ok(())
}
