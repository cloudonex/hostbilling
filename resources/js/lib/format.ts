import { usePage } from '@inertiajs/react';

import { currentLocale, tk, translate } from '@/lib/i18n';
import type { SharedProps } from '@/types';

export function formatMoney(cents: number, symbol = '$'): string {
    const sign = cents < 0 ? '-' : '';
    const value = Math.abs(cents) / 100;

    return `${sign}${symbol}${value.toLocaleString('en-US', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
}

export function useMoney(): (cents: number) => string {
    const { app } = usePage<SharedProps>().props;

    return (cents: number) => formatMoney(cents, app.symbol);
}

export function toCents(value: string | number): number {
    const parsed = typeof value === 'number' ? value : Number.parseFloat(String(value).replace(/[^0-9.-]/g, ''));

    return Number.isFinite(parsed) ? Math.round(parsed * 100) : 0;
}

export function fromCents(cents: number | null | undefined): string {
    return cents === null || cents === undefined ? '' : (cents / 100).toFixed(2);
}

/** Dates follow the page's language; English keeps the US style the app was built with. */
function dateLocale(): string {
    const locale = currentLocale();
    return locale === 'en' ? 'en-US' : locale;
}

export function formatDate(value: string | null | undefined): string {
    if (!value) {
        return '—';
    }

    const date = new Date(value.length === 10 ? `${value}T00:00:00Z` : value);

    return date.toLocaleDateString(dateLocale(), { year: 'numeric', month: 'short', day: 'numeric', timeZone: 'UTC' });
}

export function formatDateTime(value: string | null | undefined): string {
    if (!value) {
        return '—';
    }

    return new Date(value).toLocaleString(dateLocale(), { dateStyle: 'medium', timeStyle: 'short' });
}

const CYCLE_MONTHS: Record<string, number> = {
    monthly: 1,
    quarterly: 3,
    semiannually: 6,
    annually: 12,
    biennially: 24,
    triennially: 36,
    quadrennially: 48,
};

export const ONE_TIME = 'onetime';

export function isOneTime(cycle: string): boolean {
    return cycle === ONE_TIME;
}

/** Months a price covers; a one-time price counts as one so per-month maths never divides by zero. */
export function cycleMonths(cycle: string): number {
    return CYCLE_MONTHS[cycle] ?? 1;
}

/** "1 month", "12 months" or "One-time", in the page's language. */
export function cycleLabel(cycle: string): string {
    if (isOneTime(cycle)) return translate('One-time');
    const months = cycleMonths(cycle);

    return months === 1 ? translate('1 month') : translate(':count months', { count: months });
}

const CYCLE_ADJECTIVES: Record<string, string> = {
    monthly: tk('Monthly'),
    quarterly: tk('Quarterly'),
    semiannually: tk('Semiannually'),
    annually: tk('Annually'),
    biennially: tk('Biennially'),
    triennially: tk('Triennially'),
    quadrennially: tk('Quadrennially'),
};

/** "Monthly", "Annually" or "One-time", in the page's language. */
export function cycleAdjective(cycle: string): string {
    if (isOneTime(cycle)) return translate('One-time');
    return translate(CYCLE_ADJECTIVES[cycle] ?? cycle.charAt(0).toUpperCase() + cycle.slice(1));
}

export function bpsToPercent(bps: number): string {
    return `${(bps / 100).toFixed(bps % 100 === 0 ? 0 : 2)}%`;
}
