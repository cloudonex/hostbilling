use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::User;
use crate::support::i18n;
use crate::support::settings;

#[derive(Serialize, db::FromRow)]
pub struct Affiliate {
    pub id: i64,
    pub code: String,
    pub visits: i32,
    pub balance: i64,
    pub withdrawn: i64,
    pub active: bool,
}

#[derive(Serialize, db::FromRow)]
pub struct Referral {
    pub id: i64,
    pub amount: i64,
    pub commission: i64,
    pub status: String,
    pub created_at: Timestamp,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let settings = settings::get().await?;
    let user_id = user.id as i64;
    let affiliate = db::query!(
        "SELECT id, uuid, code, visits, balance, withdrawn, active FROM affiliates WHERE user_id = {user_id}"
    )
    .select_one_as::<Affiliate>()
    .await?;
    let referrals = match &affiliate {
        Some(affiliate) => {
            db::query!(
                "SELECT id, amount, commission, status, created_at FROM affiliate_referrals
             WHERE affiliate_id = {affiliate.id} ORDER BY id DESC LIMIT 100"
            )
            .select_as::<Referral>()
            .await?
        }
        None => Vec::new(),
    };
    let link = affiliate.as_ref().map(|affiliate| {
        format!(
            "{}/?ref={}",
            laravel::config().app.url.trim_end_matches('/'),
            affiliate.code
        )
    });
    let program = serde_json::json!({
        "enabled": settings.affiliate_enabled,
        "kind": settings.affiliate_commission_kind,
        "value": settings.affiliate_commission_value,
        "minimum": settings.affiliate_payout_minimum,
    });

    Ok(inertia::render(
        "Client/Affiliate",
        props! { affiliate, referrals, link, program },
    ))
}

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let settings = settings::get().await?;

    if settings.affiliate_enabled {
        let user_id = user.id as i64;
        let code = laravel::str::random(8).to_lowercase();

        db::query!(
            "INSERT INTO affiliates (user_id, code) VALUES ({user_id}, {code}) ON CONFLICT (user_id) DO NOTHING"
        )
        .insert()
        .await?;
    }

    Ok(Redirect::to("/client/affiliate"))
}

/// Moves the approved commission balance into account credit once it reaches the payout minimum.
pub async fn withdraw(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let settings = settings::get().await?;
    let user_id = user.id as i64;

    let moved = db::transaction(async |_| {
        let row = db::query!("SELECT id, uuid, balance FROM affiliates WHERE user_id = {user_id} FOR UPDATE")
            .select_one()
            .await?
            .or_abort(404)?;
        let id: i64 = row.try_get("id")?;
        let balance: i64 = row.try_get("balance")?;

        if balance < settings.affiliate_payout_minimum || balance <= 0 {
            return Ok(false);
        }

        db::query!("UPDATE affiliates SET balance = 0, withdrawn = withdrawn + {balance} WHERE id = {id}")
            .update()
            .await?;
        db::query!("UPDATE users SET credit = credit + {balance} WHERE id = {user_id}")
            .update()
            .await?;
        db::query!("INSERT INTO affiliate_payouts (affiliate_id, amount, method) VALUES ({id}, {balance}, 'credit')")
            .insert()
            .await?;

        Ok(true)
    })
    .await?;

    if moved {
        inertia::flash("success", i18n::t("Your commission was added to your account credit."))?;
    } else {
        inertia::flash("error", i18n::t("Your balance hasn't reached the payout minimum yet."))?;
    }

    Ok(Redirect::to("/client/affiliate"))
}
