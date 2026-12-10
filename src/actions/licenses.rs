//! A pool of licence keys per product, handed out one per unit when an order is paid.

use laravel::crypt;
use laravel::db;
use sha2::{Digest, Sha256};

/// Spots duplicate keys without keeping them in plain text.
fn fingerprint(key: &str) -> String {
    hex::encode(Sha256::digest(key.trim().as_bytes()))
}

/// Adds keys (one per line) to a product's pool, skipping blanks and keys it already holds.
pub async fn add(product_id: i64, keys: &str) -> laravel::Result<usize> {
    let mut added = 0;

    for key in keys.lines().map(str::trim).filter(|key| !key.is_empty()) {
        let encrypted = crypt::encrypt_string(key)?;
        let fingerprint = fingerprint(key);

        added += db::query!(
            "INSERT INTO license_keys (product_id, license_key, fingerprint) VALUES ({product_id}, {encrypted}, {fingerprint})
             ON CONFLICT (product_id, fingerprint) DO NOTHING"
        )
        .update()
        .await? as usize;
    }

    Ok(added)
}

pub async fn available(product_id: i64) -> laravel::Result<i64> {
    Ok(
        db::query!("SELECT COUNT(*) FROM license_keys WHERE product_id = {product_id} AND service_id IS NULL")
            .scalar()
            .await?
            .unwrap_or(0),
    )
}

/// Claims `quantity` unused keys for a service, or none if the pool is short.
pub async fn assign(product_id: i64, service_id: i64, quantity: i32) -> laravel::Result<Option<Vec<String>>> {
    let quantity = i64::from(quantity.max(1));

    db::transaction(async |tx| {
        let ids: Vec<i64> = db::query!(
            tx,
            "SELECT id FROM license_keys WHERE product_id = {product_id} AND service_id IS NULL
             ORDER BY id LIMIT {quantity} FOR UPDATE SKIP LOCKED"
        )
        .select_as()
        .await?;

        if (ids.len() as i64) < quantity {
            return Ok(None);
        }

        let claimed: Vec<String> = db::query!(
            tx,
            "UPDATE license_keys SET service_id = {service_id}, assigned_at = now() WHERE id IN ({...ids})
             RETURNING license_key"
        )
        .select_as()
        .await?;

        claimed
            .iter()
            .map(|key| crypt::decrypt_string(key))
            .collect::<laravel::Result<Vec<_>>>()
            .map(Some)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprints_ignore_surrounding_space() {
        assert_eq!(fingerprint(" ABC-123 "), fingerprint("ABC-123"));
        assert_ne!(fingerprint("ABC-123"), fingerprint("ABC-124"));
    }
}
