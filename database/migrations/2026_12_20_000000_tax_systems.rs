use laravel::db::{self, Transaction};

/// Taxes by where the customer is: customers' tax numbers, and each invoice and quote keeping its own tax lines.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE users
            ADD COLUMN tax_id VARCHAR(50),
            ADD COLUMN tax_id_status VARCHAR(20) NOT NULL DEFAULT '',
            ADD COLUMN tax_exempt BOOLEAN NOT NULL DEFAULT FALSE;

         ALTER TABLE invoices
            ADD COLUMN taxes JSONB NOT NULL DEFAULT '[]',
            ADD COLUMN tax_note VARCHAR(255),
            ADD COLUMN tax_inclusive BOOLEAN NOT NULL DEFAULT FALSE,
            ADD COLUMN seller_tax_id VARCHAR(50),
            ADD COLUMN customer_tax_id VARCHAR(50);

         ALTER TABLE quotes
            ADD COLUMN taxes JSONB NOT NULL DEFAULT '[]',
            ADD COLUMN tax_note VARCHAR(255),
            ADD COLUMN tax_inclusive BOOLEAN NOT NULL DEFAULT FALSE,
            ADD COLUMN seller_tax_id VARCHAR(50),
            ADD COLUMN customer_tax_id VARCHAR(50);

         UPDATE invoices SET taxes = jsonb_build_array(jsonb_build_object(
            'name', COALESCE((SELECT value->>'tax_name' FROM settings WHERE key = 'app'), 'Tax'),
            'rate', tax_rate * 10, 'amount', tax))
         WHERE tax_rate > 0 OR tax > 0;

         UPDATE quotes SET taxes = jsonb_build_array(jsonb_build_object(
            'name', COALESCE((SELECT value->>'tax_name' FROM settings WHERE key = 'app'), 'Tax'),
            'rate', tax_rate * 10, 'amount', tax))
         WHERE tax_rate > 0 OR tax > 0;"
    )
    .unprepared()
    .await?;

    Ok(())
}
