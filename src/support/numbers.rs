use laravel::db;

/// Gives a freshly inserted row its human number, like `INV-01042`...
pub async fn assign(table: &str, id: i64, prefix: &str) -> laravel::Result<String> {
    let number = format!("{prefix}{:05}", id + 1000);

    match table {
        "invoices" => {
            db::query!("UPDATE invoices SET number = {number} WHERE id = {id}")
                .update()
                .await?
        }
        "orders" => {
            db::query!("UPDATE orders SET number = {number} WHERE id = {id}")
                .update()
                .await?
        }
        "tickets" => {
            db::query!("UPDATE tickets SET number = {number} WHERE id = {id}")
                .update()
                .await?
        }
        "quotes" => {
            db::query!("UPDATE quotes SET number = {number} WHERE id = {id}")
                .update()
                .await?
        }
        _ => unreachable!("numbered table"),
    };

    Ok(number)
}

pub fn placeholder() -> String {
    format!("tmp-{}", laravel::str::ulid())
}
