import { Link } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import RichText from '@/components/RichText';
import { Check, cx } from '@/components/ui';
import { cycleMonths, isOneTime, useMoney } from '@/lib/format';
import { translate, useT } from '@/lib/i18n';
import type { ProductCard } from '@/types';

const ORDER = [
    'monthly',
    'quarterly',
    'semiannually',
    'annually',
    'biennially',
    'triennially',
    'quadrennially',
    'onetime',
];

export function termLabel(cycle: string): string {
    if (isOneTime(cycle)) return translate('One-time');
    const months = cycleMonths(cycle);
    if (months === 1) return translate('1 month');
    if (months === 12) return translate('1 year');
    if (months % 12 === 0) return translate(':count years', { count: months / 12 });
    return translate(':count months', { count: months });
}

export default function PlanGrid({ products }: { products: ProductCard[] }) {
    const t = useT();
    const money = useMoney();
    const cycles = useMemo(() => {
        const set = new Set(products.flatMap((product) => product.prices.map((price) => price.cycle)));
        return ORDER.filter((cycle) => set.has(cycle));
    }, [products]);
    const recurring = cycles.filter((value) => !isOneTime(value));
    const [cycle, setCycle] = useState(recurring[recurring.length - 1] ?? cycles[0] ?? 'monthly');

    return (
        <div>
            {recurring.length > 1 && (
                <div className="mb-10 flex justify-center">
                    <div className="inline-flex flex-wrap justify-center gap-1 rounded-full bg-slate-100 p-1">
                        {recurring.map((value) => (
                            <button
                                key={value}
                                type="button"
                                onClick={() => setCycle(value)}
                                className={cx(
                                    'rounded-full px-4 py-2 text-sm font-semibold transition',
                                    value === cycle
                                        ? 'bg-white text-brand-700 shadow-sm'
                                        : 'text-ink-500 hover:text-ink-900',
                                )}
                            >
                                {termLabel(value)}
                            </button>
                        ))}
                    </div>
                </div>
            )}

            <div
                className={cx('grid gap-6', products.length >= 3 ? 'md:grid-cols-2 lg:grid-cols-3' : 'md:grid-cols-2')}
            >
                {products.map((product) => {
                    const price =
                        product.prices.find((item) => item.cycle === cycle) ??
                        product.prices.find((item) => isOneTime(item.cycle)) ??
                        product.prices[product.prices.length - 1];
                    if (!price) return null;
                    const oneTime = isOneTime(price.cycle);
                    const months = cycleMonths(price.cycle);
                    const perMonth = Math.round(price.price / months);
                    const listPerMonth = price.list_price ? Math.round(price.list_price / months) : null;
                    const renewPerMonth = Math.round(price.renew_price / months);
                    const savings =
                        listPerMonth && listPerMonth > perMonth ? Math.round((1 - perMonth / listPerMonth) * 100) : 0;
                    const highlighted = Boolean(product.badge);

                    return (
                        <div
                            key={product.id}
                            className={cx(
                                'relative flex flex-col rounded-3xl border bg-white p-7 transition',
                                highlighted
                                    ? 'border-brand-500 shadow-xl shadow-brand-600/10 ring-1 ring-brand-500'
                                    : 'border-slate-200 hover:border-brand-300 hover:shadow-lg',
                            )}
                        >
                            {product.badge && (
                                <span className="absolute -top-3 start-7 rounded-full bg-brand-600 px-3 py-1 text-xs font-bold tracking-wide text-white uppercase">
                                    {product.badge}
                                </span>
                            )}
                            <div className="flex items-start justify-between gap-2">
                                <h3 className="text-xl font-bold">{product.name}</h3>
                                {savings > 0 && (
                                    <span className="rounded-full bg-emerald-50 px-2.5 py-1 text-xs font-bold text-emerald-700">
                                        {t('Save :percent%', { percent: savings })}
                                    </span>
                                )}
                            </div>
                            {product.tagline && <p className="mt-2 min-h-10 text-sm text-ink-500">{product.tagline}</p>}

                            <div className="mt-6">
                                {listPerMonth && listPerMonth > perMonth && (
                                    <p className="text-sm text-ink-500 line-through">{money(listPerMonth)}</p>
                                )}
                                <p className="flex items-end gap-1">
                                    <span className="font-display text-4xl font-extrabold tracking-tight">
                                        {money(perMonth)}
                                    </span>
                                    <span className="mb-1 text-sm font-medium text-ink-500">
                                        {oneTime ? t('one-time') : t('/mo')}
                                    </span>
                                </p>
                                {oneTime && price.setup_fee > 0 && (
                                    <p className="mt-1 text-xs text-ink-500">
                                        {t('+ :amount setup', { amount: money(price.setup_fee) })}
                                    </p>
                                )}
                                {!oneTime && months > 1 && (
                                    <p className="mt-1 text-xs text-ink-500">
                                        {t(':amount for :term · renews at :renewal/mo', {
                                            amount: money(price.price),
                                            term: termLabel(price.cycle),
                                            renewal: money(renewPerMonth),
                                        })}
                                    </p>
                                )}
                            </div>

                            <Link
                                href={`/order/${product.slug}?cycle=${price.cycle}`}
                                className={cx(
                                    'mt-6 inline-flex h-12 items-center justify-center rounded-xl text-sm font-bold transition',
                                    product.stock === 0 && 'pointer-events-none opacity-50',
                                    highlighted
                                        ? 'bg-brand-600 text-white hover:bg-brand-700'
                                        : 'bg-brand-50 text-brand-700 hover:bg-brand-100',
                                )}
                            >
                                {product.stock === 0
                                    ? t('Sold out')
                                    : product.hosting
                                      ? t('Choose plan')
                                      : t('Order now')}
                            </Link>

                            <ul className="mt-7 space-y-3 border-t border-slate-100 pt-6 text-sm">
                                {product.features.map((feature) => (
                                    <li key={feature} className="flex gap-2.5">
                                        <Check className="mt-0.5 text-brand-600" />
                                        <span>{feature}</span>
                                    </li>
                                ))}
                            </ul>
                            {product.description && (
                                <details className="group/details mt-6 border-t border-slate-100 pt-4">
                                    <summary className="cursor-pointer list-none text-sm font-semibold text-brand-600 hover:text-brand-700">
                                        <span className="group-open/details:hidden">{t('More details')}</span>
                                        <span className="hidden group-open/details:inline">{t('Fewer details')}</span>
                                    </summary>
                                    <RichText compact html={product.description} className="mt-3" />
                                </details>
                            )}
                        </div>
                    );
                })}
            </div>
        </div>
    );
}
