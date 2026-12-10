//! The daily billing run: renewal invoices ahead of due dates, then suspensions for overdue services.

use laravel::db;
use laravel::time::civil::Date;
use laravel::time::{Dates, ToSpan};

use crate::actions::invoices::{self, NewItem};
use crate::actions::provisioning::OVERDUE;
use crate::jobs::ServiceAction;
use crate::support::{cycle, settings};

#[derive(db::FromRow)]
struct DueService {
    id: i64,
    user_id: i64,
    billing_cycle: String,
    recurring_amount: i64,
    next_due_date: Date,
    domain: Option<String>,
    product_name: String,
}

#[derive(db::FromRow)]
struct DueDomain {
    id: i64,
    user_id: i64,
    name: String,
    billing_cycle: String,
    recurring_amount: i64,
    next_due_date: Date,
}

#[derive(Debug, Default, serde::Serialize)]
pub struct Summary {
    pub invoices: usize,
    pub suspended: usize,
}

pub async fn run() -> laravel::Result<Summary> {
    let invoices = generate_invoices().await?;
    let suspended = suspend_overdue().await?;

    Ok(Summary { invoices, suspended })
}

pub async fn generate_invoices() -> laravel::Result<usize> {
    let settings = settings::get().await?;
    let horizon = laravel::time::today().plus(settings.invoice_generate_days.days());

    let services = db::query!(
        "SELECT s.id, s.uuid, s.user_id, s.billing_cycle, s.recurring_amount, s.next_due_date, s.domain, p.name AS product_name
         FROM services s JOIN products p ON p.id = s.product_id
         WHERE s.status IN ('active', 'suspended') AND s.next_due_date <= {horizon} AND s.recurring_amount > 0
           AND s.cancel_requested_at IS NULL AND s.billing_cycle <> 'onetime'
           AND NOT EXISTS (
               SELECT 1 FROM invoice_items ii JOIN invoices i ON i.id = ii.invoice_id
               WHERE ii.related_kind = 'service' AND ii.related_id = s.id
                 AND ii.period_start = s.next_due_date AND i.status <> 'cancelled')
         ORDER BY s.user_id"
    )
    .select_as::<DueService>()
    .await?;

    let domains = db::query!(
        "SELECT d.id, d.uuid, d.user_id, d.name, d.billing_cycle, d.recurring_amount, d.next_due_date
         FROM domains d
         WHERE d.status = 'active' AND d.auto_renew AND d.next_due_date <= {horizon} AND d.recurring_amount > 0
           AND NOT EXISTS (
               SELECT 1 FROM invoice_items ii JOIN invoices i ON i.id = ii.invoice_id
               WHERE ii.related_kind = 'domain' AND ii.related_id = d.id
                 AND ii.period_start = d.next_due_date AND i.status <> 'cancelled')
         ORDER BY d.user_id"
    )
    .select_as::<DueDomain>()
    .await?;

    let mut by_user: std::collections::BTreeMap<i64, (Vec<NewItem>, Date)> = Default::default();

    for service in services {
        let Some(end) = cycle::advance(service.next_due_date, &service.billing_cycle) else {
            continue;
        };
        let name = match &service.domain {
            Some(domain) => format!("{} - {domain}", service.product_name),
            None => service.product_name.clone(),
        };
        let item = NewItem::manual(
            format!("{name} ({} - {end})", service.next_due_date),
            service.recurring_amount,
        )
        .related("service", service.id)
        .period(service.next_due_date, end);

        push(&mut by_user, service.user_id, item, service.next_due_date);
    }

    for domain in domains {
        let Some(end) = cycle::advance(domain.next_due_date, &domain.billing_cycle) else {
            continue;
        };
        let item = NewItem::manual(
            format!("Domain renewal: {} ({} - {end})", domain.name, domain.next_due_date),
            domain.recurring_amount,
        )
        .related("domain", domain.id)
        .period(domain.next_due_date, end);

        push(&mut by_user, domain.user_id, item, domain.next_due_date);
    }

    let count = by_user.len();

    for (user_id, (items, due_date)) in by_user {
        let invoice = invoices::create(user_id, items, Some(due_date), None).await?;
        invoices::apply_credit(invoice.id).await?;

        if let Some(invoice) = invoices::find(invoice.id).await?
            && invoice.status == "unpaid"
        {
            invoices::notify_created(&invoice).await?;
        }
    }

    Ok(count)
}

fn push(by_user: &mut std::collections::BTreeMap<i64, (Vec<NewItem>, Date)>, user_id: i64, item: NewItem, due: Date) {
    let entry = by_user.entry(user_id).or_insert_with(|| (Vec::new(), due));
    entry.0.push(item);
    entry.1 = entry.1.min(due);
}

pub async fn suspend_overdue() -> laravel::Result<usize> {
    let settings = settings::get().await?;
    let cutoff = laravel::time::today().minus(settings.suspend_after_days.days());

    let ids = db::query!(
        "SELECT DISTINCT s.id FROM services s
         JOIN invoice_items ii ON ii.related_kind = 'service' AND ii.related_id = s.id
         JOIN invoices i ON i.id = ii.invoice_id
         WHERE s.status = 'active' AND i.status = 'unpaid' AND i.due_date < {cutoff}"
    )
    .select_as::<i64>()
    .await?;

    for service_id in &ids {
        ServiceAction {
            service_id: *service_id,
            action: "suspend".into(),
            reason: Some(OVERDUE.into()),
        }
        .dispatch()
        .await?;
    }

    Ok(ids.len())
}
