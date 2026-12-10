use laravel::time::civil::Date;
use laravel::time::{Dates, ToSpan};

use crate::support::i18n;

/// Recurring billing cycles and their length in months.
pub const CYCLES: [(&str, i32); 7] = [
    ("monthly", 1),
    ("quarterly", 3),
    ("semiannually", 6),
    ("annually", 12),
    ("biennially", 24),
    ("triennially", 36),
    ("quadrennially", 48),
];

/// A single payment that never renews: setup work, a lifetime licence, a download.
pub const ONE_TIME: &str = "onetime";

/// Every cycle a price may use, recurring ones first.
pub fn all() -> Vec<&'static str> {
    CYCLES.iter().map(|(name, _)| *name).chain([ONE_TIME]).collect()
}

/// Months in a cycle; a one-time price lasts zero months.
pub fn months(cycle: &str) -> Option<i32> {
    if cycle == ONE_TIME {
        return Some(0);
    }

    CYCLES
        .iter()
        .find(|(name, _)| *name == cycle)
        .map(|(_, months)| *months)
}

pub fn is_valid(cycle: &str) -> bool {
    months(cycle).is_some()
}

pub fn is_recurring(cycle: &str) -> bool {
    months(cycle).is_some_and(|months| months > 0)
}

pub fn label(cycle: &str) -> String {
    match months(cycle) {
        Some(0) => i18n::t("One-time"),
        Some(1) => i18n::t("1 month"),
        Some(months) => i18n::t_with(":count months", &[("count", &months)]),
        None => cycle.to_owned(),
    }
}

/// The end of a term that starts on `date`, or `None` for a one-time purchase.
pub fn advance(date: Date, cycle: &str) -> Option<Date> {
    match months(cycle) {
        Some(0) => None,
        months => Some(date.plus(months.unwrap_or(1).months())),
    }
}

/// SQL that sorts `product_prices.cycle` from shortest to longest, one-time last.
pub const SQL_ORDER: &str = "CASE cycle WHEN 'monthly' THEN 1 WHEN 'quarterly' THEN 3 WHEN 'semiannually' THEN 6
    WHEN 'annually' THEN 12 WHEN 'biennially' THEN 24 WHEN 'triennially' THEN 36 WHEN 'quadrennially' THEN 48 ELSE 99 END";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_time_purchases_never_renew() {
        let today = Date::constant(2026, 12, 10);

        assert_eq!(advance(today, ONE_TIME), None);
        assert_eq!(advance(today, "annually"), Some(Date::constant(2027, 12, 10)));
        assert!(!is_recurring(ONE_TIME));
        assert_eq!(label(ONE_TIME), "One-time");
    }
}
