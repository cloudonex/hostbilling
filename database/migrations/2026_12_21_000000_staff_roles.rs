use laravel::db::{self, Transaction};

/// Staff roles: each grants a set of permissions, and the Administrator role grants everything. Everyone already
/// on the staff becomes an Administrator, so nobody loses access.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE roles (
            id BIGSERIAL PRIMARY KEY,
            uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid(),
            name VARCHAR(80) NOT NULL UNIQUE,
            description VARCHAR(255),
            permissions JSONB NOT NULL DEFAULT '[]',
            administrator BOOLEAN NOT NULL DEFAULT FALSE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
         );

         INSERT INTO roles (name, description, administrator)
         VALUES ('Administrator', 'Full access, including staff and roles.', TRUE);

         INSERT INTO roles (name, description, permissions) VALUES
            ('Support', 'Looks after clients, their services and domains.',
             '[\"clients.view\", \"clients.manage\", \"clients.impersonate\", \"orders.view\", \"services.view\",
               \"services.manage\", \"domains.view\", \"domains.manage\", \"invoices.view\", \"quotes.view\"]'),
            ('Billing', 'Handles invoices, quotes, payments and orders.',
             '[\"clients.view\", \"orders.view\", \"orders.manage\", \"invoices.view\", \"invoices.manage\",
               \"quotes.view\", \"quotes.manage\", \"affiliates.manage\"]');

         ALTER TABLE users ADD COLUMN staff_role_id BIGINT REFERENCES roles (id) ON DELETE RESTRICT;

         UPDATE users SET staff_role_id = (SELECT id FROM roles WHERE administrator) WHERE role = 'admin';"
    )
    .unprepared()
    .await?;

    Ok(())
}
