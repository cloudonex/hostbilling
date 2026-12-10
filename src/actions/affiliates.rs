use laravel::db;

use crate::support::settings::Settings;

pub async fn record_referral(
    affiliate_id: i64,
    order_id: i64,
    user_id: i64,
    amount: i64,
    settings: &Settings,
) -> laravel::Result<()> {
    let row = db::query!(
        "SELECT user_id, commission_kind, commission_value FROM affiliates WHERE id = {affiliate_id} AND active"
    )
    .select_one()
    .await?;
    let Some(row) = row else {
        return Ok(());
    };
    let affiliate_user: i64 = row.try_get("user_id")?;

    if affiliate_user == user_id {
        return Ok(());
    }

    let kind: Option<String> = row.try_get("commission_kind")?;
    let value: Option<i64> = row.try_get("commission_value")?;
    let kind = kind.unwrap_or_else(|| settings.affiliate_commission_kind.clone());
    let value = value.unwrap_or(settings.affiliate_commission_value);
    let commission = if kind == "percent" {
        amount * value / 10_000
    } else {
        value.min(amount)
    };

    db::query!(
        "INSERT INTO affiliate_referrals (affiliate_id, order_id, referred_user_id, amount, commission)
         VALUES ({affiliate_id}, {order_id}, {user_id}, {amount}, {commission})"
    )
    .insert()
    .await?;

    db::query!("UPDATE users SET referred_by = COALESCE(referred_by, {affiliate_id}) WHERE id = {user_id}")
        .update()
        .await?;

    Ok(())
}

/// A referred order's invoice was paid: its commission joins the affiliate's balance.
pub async fn approve_for_order(order_id: i64) -> laravel::Result<()> {
    let approved = db::query!(
        "UPDATE affiliate_referrals SET status = 'approved', updated_at = now()
         WHERE order_id = {order_id} AND status = 'pending' RETURNING affiliate_id, commission"
    )
    .update_returning_all()
    .await?;

    for row in approved {
        let affiliate_id: i64 = row.try_get("affiliate_id")?;
        let commission: i64 = row.try_get("commission")?;

        db::query!("UPDATE affiliates SET balance = balance + {commission} WHERE id = {affiliate_id}")
            .update()
            .await?;
    }

    Ok(())
}

pub async fn find_by_code(code: &str) -> laravel::Result<Option<i64>> {
    db::query!("SELECT id FROM affiliates WHERE code = {code} AND active")
        .scalar()
        .await
}

pub async fn count_visit(affiliate_id: i64) -> laravel::Result<()> {
    db::query!("UPDATE affiliates SET visits = visits + 1 WHERE id = {affiliate_id}")
        .update()
        .await?;

    Ok(())
}
