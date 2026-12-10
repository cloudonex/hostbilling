use laravel::db::{self, Transaction};

/// What staff changed, and when, from where; see `support::audit`. The names are copied so an entry still
/// says who it was after their account is gone.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE audit_logs (
            id BIGSERIAL PRIMARY KEY,
            actor_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
            actor_name VARCHAR(255) NOT NULL,
            actor_email VARCHAR(255) NOT NULL,
            client_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
            client_name VARCHAR(255),
            action VARCHAR(60) NOT NULL,
            description VARCHAR(255) NOT NULL,
            subject VARCHAR(255),
            detail VARCHAR(500),
            method VARCHAR(10) NOT NULL,
            path VARCHAR(500) NOT NULL,
            ip VARCHAR(64),
            user_agent VARCHAR(500),
            created_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )"
    )
    .unprepared()
    .await?;
    db::query!(tx, "CREATE INDEX audit_logs_created_at ON audit_logs (created_at DESC)")
        .unprepared()
        .await?;
    db::query!(tx, "CREATE INDEX audit_logs_actor_id ON audit_logs (actor_id)")
        .unprepared()
        .await?;

    Ok(())
}
