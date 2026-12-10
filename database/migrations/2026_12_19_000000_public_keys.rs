use laravel::db::{self, Transaction};

/// Every record that appears in a URL gets a random key, so URLs don't reveal how many invoices, clients or
/// orders there are. Rows still refer to each other by their numeric ids.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE users ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE invoices ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE orders ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE quotes ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE services ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE domains ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE affiliates ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE products ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE product_groups ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE pages ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE announcements ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE coupons ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE tlds ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE servers ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();
         ALTER TABLE media ADD COLUMN uuid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid();"
    )
    .unprepared()
    .await?;

    Ok(())
}
