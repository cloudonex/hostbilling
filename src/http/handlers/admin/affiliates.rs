use crate::support::{i18n, keys};
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

#[derive(Serialize, db::FromRow)]
struct AffiliateRow {
    id: i64,
    uuid: Uuid,
    user_uuid: Uuid,
    user_id: i64,
    client: String,
    email: String,
    code: String,
    commission_kind: Option<String>,
    commission_value: Option<i64>,
    visits: i32,
    balance: i64,
    withdrawn: i64,
    active: bool,
    referrals: i64,
    pending: i64,
}

#[derive(Serialize, db::FromRow)]
struct ReferralRow {
    id: i64,
    uuid: Uuid,
    order_uuid: Option<Uuid>,
    affiliate: String,
    order_id: Option<i64>,
    order_number: Option<String>,
    referred: Option<String>,
    amount: i64,
    commission: i64,
    status: String,
    created_at: Timestamp,
}

pub async fn index() -> laravel::Result<Page> {
    let affiliates = db::query!(
        "SELECT a.id, a.uuid, a.user_id, u.uuid AS user_uuid, u.name AS client, u.email, a.code, a.commission_kind, a.commission_value, a.visits,
            a.balance, a.withdrawn, a.active,
            (SELECT COUNT(*) FROM affiliate_referrals r WHERE r.affiliate_id = a.id) AS referrals,
            (SELECT COALESCE(SUM(commission), 0) FROM affiliate_referrals r WHERE r.affiliate_id = a.id AND r.status = 'pending')::bigint AS pending
         FROM affiliates a JOIN users u ON u.id = a.user_id ORDER BY a.balance DESC, a.id DESC"
    )
    .select_as::<AffiliateRow>()
    .await?;
    let referrals = db::query!(
        "SELECT r.id, u.name AS affiliate, r.order_id, o.uuid AS order_uuid, o.number AS order_number, ru.name AS referred, r.amount, r.commission,
            r.status, r.created_at
         FROM affiliate_referrals r JOIN affiliates a ON a.id = r.affiliate_id JOIN users u ON u.id = a.user_id
         LEFT JOIN orders o ON o.id = r.order_id LEFT JOIN users ru ON ru.id = r.referred_user_id
         ORDER BY r.id DESC LIMIT 100"
    )
    .select_as::<ReferralRow>()
    .await?;

    Ok(inertia::render("Admin/Affiliates", props! { affiliates, referrals }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct AffiliateForm {
    pub commission_kind: Option<String>,
    pub commission_value: Option<i64>,
    pub active: bool,
}

pub async fn update(Params(key): Params<Uuid>, Valid(form): Valid<AffiliateForm>) -> laravel::Result<Redirect> {
    let id = keys::affiliate(key).await?;
    db::query!(
        "UPDATE affiliates SET commission_kind = {form.commission_kind}, commission_value = {form.commission_value},
            active = {form.active} WHERE id = {id}"
    )
    .update()
    .await?;

    inertia::flash("success", i18n::t("Affiliate saved."))?;

    Ok(Redirect::to("/admin/affiliates"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Payout {
    #[validate(required, min_value(1))]
    pub amount: i64,
    #[validate(required, max_length(40))]
    pub method: String,
    #[validate(max_length(255))]
    pub reference: Option<String>,
}

/// Records a commission paid out by PayPal, bank or other means outside the system.
pub async fn payout(Params(key): Params<Uuid>, Valid(form): Valid<Payout>) -> laravel::Result<Redirect> {
    let id = keys::affiliate(key).await?;
    let paid = db::query!(
        "UPDATE affiliates SET balance = balance - {form.amount}, withdrawn = withdrawn + {form.amount}
         WHERE id = {id} AND balance >= {form.amount}"
    )
    .update()
    .await?;

    if paid == 0 {
        laravel::validation::invalid!(amount => i18n::t("The payout is larger than the affiliate's balance."));
    }

    db::query!(
        "INSERT INTO affiliate_payouts (affiliate_id, amount, method, reference) VALUES ({id}, {form.amount}, {form.method}, {form.reference})"
    )
    .insert()
    .await?;

    inertia::flash("success", i18n::t("Payout recorded."))?;

    Ok(Redirect::to("/admin/affiliates"))
}
