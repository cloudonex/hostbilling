use laravel::db::{self, Transaction};

/// Support tickets: clients write to a department, staff answer, and either side can attach files. Staff can
/// also leave internal notes that clients never see. The Support role gains the new ticket permissions.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE ticket_departments (
            id BIGSERIAL PRIMARY KEY,
            uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid(),
            name VARCHAR(80) NOT NULL UNIQUE,
            description VARCHAR(255),
            email VARCHAR(255),
            visible BOOLEAN NOT NULL DEFAULT TRUE,
            sort INTEGER NOT NULL DEFAULT 0,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
         );

         INSERT INTO ticket_departments (name, description, sort) VALUES
            ('Technical support', 'Help with your services, websites, email and domains.', 1),
            ('Billing', 'Questions about invoices, payments and your account.', 2),
            ('Sales', 'Questions before you buy.', 3);

         CREATE TABLE tickets (
            id BIGSERIAL PRIMARY KEY,
            uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid(),
            number VARCHAR(40) NOT NULL UNIQUE,
            user_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
            department_id BIGINT NOT NULL REFERENCES ticket_departments (id) ON DELETE RESTRICT,
            subject VARCHAR(200) NOT NULL,
            status VARCHAR(20) NOT NULL DEFAULT 'open',
            priority VARCHAR(10) NOT NULL DEFAULT 'medium',
            assigned_to BIGINT REFERENCES users (id) ON DELETE SET NULL,
            service_id BIGINT REFERENCES services (id) ON DELETE SET NULL,
            domain_id BIGINT REFERENCES domains (id) ON DELETE SET NULL,
            last_reply_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            closed_at TIMESTAMPTZ,
            rating SMALLINT,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
         );
         CREATE INDEX tickets_status ON tickets (status, last_reply_at);
         CREATE INDEX tickets_user ON tickets (user_id, last_reply_at);

         CREATE TABLE ticket_messages (
            id BIGSERIAL PRIMARY KEY,
            ticket_id BIGINT NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
            author_id BIGINT REFERENCES users (id) ON DELETE SET NULL,
            author_name VARCHAR(255) NOT NULL,
            staff BOOLEAN NOT NULL DEFAULT FALSE,
            internal BOOLEAN NOT NULL DEFAULT FALSE,
            body TEXT NOT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now()
         );
         CREATE INDEX ticket_messages_ticket ON ticket_messages (ticket_id, id);

         CREATE TABLE ticket_attachments (
            id BIGSERIAL PRIMARY KEY,
            uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid(),
            message_id BIGINT NOT NULL REFERENCES ticket_messages (id) ON DELETE CASCADE,
            disk VARCHAR(40) NOT NULL,
            path VARCHAR(500) NOT NULL,
            name VARCHAR(255) NOT NULL,
            mime VARCHAR(120),
            size BIGINT NOT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now()
         );
         CREATE INDEX ticket_attachments_message ON ticket_attachments (message_id);

         CREATE TABLE canned_replies (
            id BIGSERIAL PRIMARY KEY,
            uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid(),
            title VARCHAR(120) NOT NULL,
            body TEXT NOT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
         );

         UPDATE roles SET permissions = permissions || '[\"tickets.view\", \"tickets.manage\"]'::jsonb
         WHERE name = 'Support' AND NOT administrator;"
    )
    .unprepared()
    .await?;

    Ok(())
}
