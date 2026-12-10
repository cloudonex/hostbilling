use laravel::db;
use laravel::time::{Dates, ToSpan};

use crate::actions::cart::{self, Cart, Line};
use crate::actions::invoices::{self, Invoice, NewItem};
use crate::actions::{activity, affiliates};
use crate::mail::{self, Notice};
use crate::support::i18n;
use crate::support::{cycle, numbers, settings, tax};

pub struct Placed {
    pub order_id: i64,
    pub invoice: Invoice,
}

/// Turns a cart into an order: pending services and domains, one invoice, coupon use and affiliate referral.
pub async fn place(cart: &Cart, user_id: i64, payment_method: &str, ip: Option<String>) -> laravel::Result<Placed> {
    let settings = settings::get().await?;
    let mut cart = cart.clone();
    cart.user_id = Some(user_id);
    let client = crate::models::User::find(user_id as u64)
        .await?
        .ok_or_else(|| laravel::Error::msg("order for a missing client"))?;
    let priced = cart::price(&cart, &tax::Customer::of(&client)).await?;
    let today = laravel::time::today();

    let placed = db::transaction(async |_| {
        let placeholder = numbers::placeholder();
        let affiliate_id = cart.affiliate_id.filter(|_| settings.affiliate_enabled);

        let order_id = db::query!(
            "INSERT INTO orders (number, user_id, coupon_code, subtotal, discount, tax, total, affiliate_id, payment_method, ip_address)
             VALUES ({placeholder}, {user_id}, {priced.coupon}, {priced.subtotal}, {priced.discount}, {priced.tax},
                {priced.total}, {affiliate_id}, {payment_method}, {ip}) RETURNING id"
        )
        .insert_returning_id()
        .await?
        .expect("order id");
        let order_number = numbers::assign("orders", order_id, &settings.order_prefix).await?;

        let mut items = Vec::new();
        let mut service_keys: Vec<(String, i64)> = Vec::new();

        for line in priced.lines.iter().filter(|line| line.kind == "product") {
            reserve_stock(line).await?;
            let service_id = create_service(line, user_id, order_id, today).await?;
            service_keys.push((line.key.clone(), service_id));
            items.extend(line_items(line, "service", service_id, today));
        }

        for line in priced.lines.iter().filter(|line| line.kind == "domain") {
            let service_id = line
                .for_key
                .as_ref()
                .and_then(|key| service_keys.iter().find(|(service_key, _)| service_key == key))
                .map(|(_, id)| *id);
            let domain_id = create_domain(line, user_id, order_id, service_id, today, &settings.default_nameservers).await?;
            items.extend(line_items(line, "domain", domain_id, today));
        }

        if let Some(code) = &priced.coupon {
            if priced.discount > 0 {
                items.push(NewItem::manual(format!("Promotion code {code}"), -priced.discount).related("discount", order_id));
            }
            db::query!("UPDATE coupons SET uses = uses + 1 WHERE upper(code) = upper({code})").update().await?;
        }

        let invoice = invoices::create(user_id, items, Some(today), Some(format!("Order {order_number}"))).await?;

        db::query!("UPDATE orders SET invoice_id = {invoice.id} WHERE id = {order_id}").update().await?;
        db::query!("UPDATE carts SET completed_at = now(), user_id = {user_id} WHERE id = {cart.id}").update().await?;

        if let Some(affiliate_id) = affiliate_id {
            affiliates::record_referral(affiliate_id, order_id, user_id, priced.subtotal - priced.discount, &settings).await?;
        }

        activity::log(Some(user_id), Some(user_id), "order.placed", &format!("Order {order_number} placed")).await?;

        Ok(Placed { order_id, invoice })
    })
    .await?;

    if placed.invoice.total == 0 {
        invoices::apply_payment(
            placed.invoice.id,
            "free",
            Some(&format!("free-{}", placed.invoice.id)),
            0,
            0,
            None,
        )
        .await?;
    } else {
        invoices::apply_credit(placed.invoice.id).await?;
    }

    notify(&placed, &settings).await?;

    Ok(placed)
}

async fn create_service(
    line: &Line,
    user_id: i64,
    order_id: i64,
    today: laravel::time::civil::Date,
) -> laravel::Result<i64> {
    let product_id = line.product_id.expect("product line");
    let options = serde_json::to_value(&line.options)?;
    let answers = serde_json::to_value(&line.answers)?;
    let next_due = cycle::advance(today, &line.cycle);
    let recurring = line.recurring - line.recurring_discount;
    let first_amount = line.amount - line.discount + line.setup_fee;
    let server_id: Option<i64> = db::query!("SELECT server_id FROM products WHERE id = {product_id}")
        .scalar()
        .await?
        .flatten();

    let id = db::query!(
        "INSERT INTO services (user_id, order_id, product_id, server_id, domain, billing_cycle, first_amount,
            recurring_amount, options, registration_date, next_due_date, quantity, custom_fields)
         VALUES ({user_id}, {order_id}, {product_id}, {server_id}, {line.domain}, {line.cycle}, {first_amount},
            {recurring}, {options}, {today}, {next_due}, {line.quantity}, {answers}) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("service id");

    Ok(id)
}

/// Takes the line's units out of stock, failing the order if someone bought the last ones first.
async fn reserve_stock(line: &Line) -> laravel::Result<()> {
    let product_id = line.product_id.expect("product line");
    let reserved = db::query!(
        "UPDATE products SET stock = stock - {line.quantity}
         WHERE id = {product_id} AND (stock IS NULL OR stock >= {line.quantity})"
    )
    .update()
    .await?;

    if reserved == 0 {
        laravel::validation::invalid!(quantity => i18n::t_with("Sorry, :product just sold out.", &[("product", &line.title)]));
    }

    Ok(())
}

async fn create_domain(
    line: &Line,
    user_id: i64,
    order_id: i64,
    service_id: Option<i64>,
    today: laravel::time::civil::Date,
    nameservers: &[String],
) -> laravel::Result<i64> {
    let name = line.domain.clone().unwrap_or_default();
    let tld = name
        .split_once('.')
        .map(|(_, rest)| format!(".{rest}"))
        .unwrap_or_default();
    let kind = line.domain_mode.clone().unwrap_or_else(|| "register".into());
    let next_due = today.plus(line.years.years());
    let nameservers = serde_json::to_value(nameservers)?;
    let epp = line
        .epp_code
        .as_deref()
        .map(laravel::crypt::encrypt_string)
        .transpose()?;

    let id = db::query!(
        "INSERT INTO domains (user_id, order_id, service_id, name, tld, kind, years, first_amount, recurring_amount,
            next_due_date, nameservers, epp_code)
         VALUES ({user_id}, {order_id}, {service_id}, {name}, {tld}, {kind}, {line.years}, {line.amount},
            {line.recurring}, {next_due}, {nameservers}, {epp}) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("domain id");

    Ok(id)
}

fn line_items(line: &Line, kind: &'static str, related_id: i64, today: laravel::time::civil::Date) -> Vec<NewItem> {
    let title = if line.quantity > 1 {
        format!("{} × {}", line.title, line.quantity)
    } else {
        line.title.clone()
    };
    let mut description = match (&line.subtitle, line.kind) {
        (Some(subtitle), "domain") => format!("{subtitle}: {title} ({})", line.cycle_label),
        (Some(domain), _) => format!("{title} - {domain} ({})", line.cycle_label),
        (None, _) => format!("{title} ({})", line.cycle_label),
    };

    for option in &line.options {
        description.push_str(&format!("\n{}: {}", option.name, option.label));
    }
    if line.free {
        description.push_str("\nFree first year with your hosting plan");
    }

    let mut item = NewItem::manual(description, line.amount).related(kind, related_id);
    if line.kind == "domain" {
        item = item.period(today, today.plus(line.years.years()));
    } else if let Some(end) = cycle::advance(today, &line.cycle) {
        item = item.period(today, end);
    }
    let mut items = vec![item];

    if line.setup_fee > 0 {
        items.push(NewItem::manual(format!("Setup fee: {}", line.title), line.setup_fee).related("setup", related_id));
    }

    items
}

async fn notify(placed: &Placed, settings: &settings::Settings) -> laravel::Result<()> {
    let invoice = invoices::find(placed.invoice.id).await?.expect("invoice");
    let email: String = db::query!("SELECT email FROM users WHERE id = {invoice.user_id}")
        .scalar()
        .await?
        .unwrap_or_default();
    let order_key = crate::support::keys::order_key(placed.order_id).await?;
    let number: String = db::query!("SELECT number FROM orders WHERE id = {placed.order_id}")
        .scalar()
        .await?
        .unwrap_or_default();

    let locale = i18n::for_user(invoice.user_id).await?;
    let notice = i18n::using(&locale, || {
        let notice = Notice::new(i18n::t_with("Order :number received", &[("number", &number)]))
            .line(i18n::t_with(
                "Thank you for your order with :company.",
                &[("company", &settings.company_name)],
            ))
            .detail(i18n::t("Order"), &number)
            .detail(i18n::t("Invoice"), &invoice.number)
            .detail(i18n::t("Total"), mail::money(invoice.total, &settings.currency_symbol));

        if invoice.status == "paid" {
            notice.line(i18n::t(
                "Your payment is complete. We'll email you as soon as your services are ready.",
            ))
        } else {
            notice
                .line(i18n::t("Your order will be processed as soon as the invoice is paid."))
                .action(
                    i18n::t("Pay invoice"),
                    mail::url(&format!("/client/invoices/{}", invoice.uuid)),
                )
        }
    });

    notice.send_to(&email).await?;

    let staff_locale = i18n::for_staff().await?;
    let staff_notice = i18n::using(&staff_locale, || {
        Notice::new(i18n::t_with("New order :number", &[("number", &number)]))
            .line(i18n::t("A new order has been placed."))
            .detail(i18n::t("Order"), &number)
            .detail(i18n::t("Total"), mail::money(invoice.total, &settings.currency_symbol))
            .action(
                i18n::t("Review order"),
                mail::url(&format!("/admin/orders/{order_key}")),
            )
    });

    staff_notice.send_to(&settings.company_email).await
}
