//! Records appear in URLs by a random key instead of their numeric id, so a URL such as `/client/invoices/3`
//! can't reveal how many invoices there are or lead to the next one. Each function finds the id for a key, or
//! answers `404`; each `*_key` function goes the other way, for building a URL.

use laravel::db;
use laravel::prelude::*;
use laravel::str::Uuid;

/// A client, never a member of staff: client pages can set passwords, so they must never reach staff accounts.
pub async fn client(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM users WHERE uuid = {key} AND role = 'client'")
        .scalar()
        .await?;
    id.or_abort(404)
}

pub async fn staff(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM users WHERE uuid = {key} AND role = 'admin'")
        .scalar()
        .await?;
    id.or_abort(404)
}

pub async fn role(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM roles WHERE uuid = {key}").scalar().await?;
    id.or_abort(404)
}

pub async fn invoice(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM invoices WHERE uuid = {key}")
        .scalar()
        .await?;
    id.or_abort(404)
}

pub async fn order(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM orders WHERE uuid = {key}").scalar().await?;
    id.or_abort(404)
}

pub async fn quote(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM quotes WHERE uuid = {key}").scalar().await?;
    id.or_abort(404)
}

pub async fn service(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM services WHERE uuid = {key}")
        .scalar()
        .await?;
    id.or_abort(404)
}

pub async fn domain(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM domains WHERE uuid = {key}").scalar().await?;
    id.or_abort(404)
}

pub async fn ticket(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM tickets WHERE uuid = {key}").scalar().await?;
    id.or_abort(404)
}

pub async fn department(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM ticket_departments WHERE uuid = {key}")
        .scalar()
        .await?;
    id.or_abort(404)
}

pub async fn canned_reply(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM canned_replies WHERE uuid = {key}")
        .scalar()
        .await?;
    id.or_abort(404)
}

pub async fn affiliate(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM affiliates WHERE uuid = {key}")
        .scalar()
        .await?;
    id.or_abort(404)
}

pub async fn product(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM products WHERE uuid = {key}")
        .scalar()
        .await?;
    id.or_abort(404)
}

pub async fn group(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM product_groups WHERE uuid = {key}")
        .scalar()
        .await?;
    id.or_abort(404)
}

pub async fn page(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM pages WHERE uuid = {key}").scalar().await?;
    id.or_abort(404)
}

pub async fn announcement(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM announcements WHERE uuid = {key}")
        .scalar()
        .await?;
    id.or_abort(404)
}

pub async fn coupon(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM coupons WHERE uuid = {key}").scalar().await?;
    id.or_abort(404)
}

pub async fn tld(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM tlds WHERE uuid = {key}").scalar().await?;
    id.or_abort(404)
}

pub async fn server(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM servers WHERE uuid = {key}").scalar().await?;
    id.or_abort(404)
}

pub async fn media(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM media WHERE uuid = {key}").scalar().await?;
    id.or_abort(404)
}

pub async fn client_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM users WHERE id = {id}").scalar().await?;
    key.or_abort(404)
}

pub async fn invoice_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM invoices WHERE id = {id}").scalar().await?;
    key.or_abort(404)
}

pub async fn order_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM orders WHERE id = {id}").scalar().await?;
    key.or_abort(404)
}

pub async fn quote_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM quotes WHERE id = {id}").scalar().await?;
    key.or_abort(404)
}

pub async fn service_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM services WHERE id = {id}").scalar().await?;
    key.or_abort(404)
}

pub async fn domain_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM domains WHERE id = {id}").scalar().await?;
    key.or_abort(404)
}

pub async fn product_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM products WHERE id = {id}").scalar().await?;
    key.or_abort(404)
}

pub async fn page_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM pages WHERE id = {id}").scalar().await?;
    key.or_abort(404)
}

pub async fn affiliate_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM affiliates WHERE id = {id}")
        .scalar()
        .await?;
    key.or_abort(404)
}

pub async fn group_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM product_groups WHERE id = {id}")
        .scalar()
        .await?;
    key.or_abort(404)
}

pub async fn announcement_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM announcements WHERE id = {id}")
        .scalar()
        .await?;
    key.or_abort(404)
}

pub async fn coupon_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM coupons WHERE id = {id}").scalar().await?;
    key.or_abort(404)
}

pub async fn tld_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM tlds WHERE id = {id}").scalar().await?;
    key.or_abort(404)
}

pub async fn server_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM servers WHERE id = {id}").scalar().await?;
    key.or_abort(404)
}

pub async fn media_key(id: i64) -> laravel::Result<Uuid> {
    let key: Option<Uuid> = db::query!("SELECT uuid FROM media WHERE id = {id}").scalar().await?;
    key.or_abort(404)
}

pub async fn help_category(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM help_categories WHERE uuid = {key}")
        .scalar()
        .await?;
    id.or_abort(404)
}

pub async fn help_section(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM help_sections WHERE uuid = {key}")
        .scalar()
        .await?;
    id.or_abort(404)
}

pub async fn help_article(key: Uuid) -> laravel::Result<i64> {
    let id: Option<i64> = db::query!("SELECT id FROM help_articles WHERE uuid = {key}")
        .scalar()
        .await?;
    id.or_abort(404)
}
