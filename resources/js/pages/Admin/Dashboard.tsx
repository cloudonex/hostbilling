import { Head, Link, router } from '@inertiajs/react';

import { Button, Card, CardHeader, Empty, Stat, StatusBadge, Table, Td, Th } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useCan } from '@/lib/access';
import { formatDate, formatDateTime, useMoney } from '@/lib/format';
import { tk, useT } from '@/lib/i18n';

type Stats = {
    month_revenue: number;
    last_month_revenue: number;
    pending_orders: number;
    unpaid_invoices: number;
    unpaid_total: number;
    overdue_invoices: number;
    active_services: number;
    active_domains: number;
    clients: number;
    mrr: number;
};
export type OrderRow = {
    id: number;
    uuid: string;
    number: string;
    client: string;
    user_id: number;
    user_uuid: string;
    status: string;
    total: number;
    invoice_status: string | null;
    payment_method: string | null;
    created_at: string;
};
type Attention = {
    id: number;
    uuid: string;
    kind: 'setup' | 'domain' | 'cancellation';
    title: string;
    client: string;
    note: string | null;
};
type Activity = { id: number; action: string; description: string; client: string | null; created_at: string };

const ATTENTION_LABEL = {
    setup: tk('Needs setup'),
    domain: tk('Register domain'),
    cancellation: tk('Cancellation request'),
} as const;

export default function Dashboard({
    stats,
    revenue,
    finances,
    orders,
    attention,
    activity,
}: {
    stats: Stats;
    revenue: { day: string; amount: number }[];
    /** Revenue figures are only for staff who may see invoices. */
    finances: boolean;
    orders: OrderRow[];
    attention: Attention[];
    activity: Activity[];
}) {
    const t = useT();
    const can = useCan();
    const money = useMoney();
    const max = Math.max(1, ...revenue.map((day) => day.amount));
    const total30 = revenue.reduce((sum, day) => sum + day.amount, 0);
    const change =
        stats.last_month_revenue > 0
            ? Math.round(((stats.month_revenue - stats.last_month_revenue) / stats.last_month_revenue) * 100)
            : null;

    return (
        <AdminLayout>
            <Head title={t('Admin dashboard')} />
            <div className="mb-6 flex flex-wrap items-end justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-bold tracking-tight">{t('Dashboard')}</h1>
                    <p className="mt-1 text-sm text-ink-500">{t('Your business at a glance.')}</p>
                </div>
                {can('invoices.manage') && (
                    <Button variant="secondary" onClick={() => router.post('/admin/billing-run')}>
                        {t('Run billing now')}
                    </Button>
                )}
            </div>

            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                {finances && (
                    <>
                        <Stat
                            label={t('Revenue this month')}
                            value={money(stats.month_revenue)}
                            hint={
                                change === null
                                    ? t('No revenue last month')
                                    : t(':change% vs last month', { change: `${change >= 0 ? '+' : ''}${change}` })
                            }
                            tone="good"
                        />
                        <Stat
                            label={t('Monthly recurring')}
                            value={money(stats.mrr)}
                            hint={t(':count active services', { count: stats.active_services })}
                        />
                        <Stat
                            label={t('Unpaid invoices')}
                            value={money(stats.unpaid_total)}
                            hint={t(':unpaid unpaid · :overdue overdue', {
                                unpaid: stats.unpaid_invoices,
                                overdue: stats.overdue_invoices,
                            })}
                            tone={stats.overdue_invoices > 0 ? 'warn' : 'default'}
                        />
                    </>
                )}
                <Stat
                    label={t('Clients')}
                    value={stats.clients}
                    hint={t(':count active domains', { count: stats.active_domains })}
                />
            </div>

            <div className="mt-6 grid gap-6 xl:grid-cols-3">
                {finances && (
                    <Card className="xl:col-span-2">
                        <CardHeader title={t('Revenue, last 30 days')} description={money(total30)} />
                        <div className="flex h-48 items-end gap-1 px-5 pt-4 pb-5">
                            {revenue.map((day) => (
                                <div key={day.day} className="group relative flex h-full flex-1 items-end">
                                    <div
                                        className="w-full rounded-t bg-brand-500/80 transition group-hover:bg-brand-600"
                                        style={{ height: `${Math.max(2, (day.amount / max) * 100)}%` }}
                                    />
                                    <div className="pointer-events-none absolute bottom-full left-1/2 z-10 mb-1 hidden -translate-x-1/2 rounded bg-ink-900 px-2 py-1 text-xs whitespace-nowrap text-white group-hover:block">
                                        {formatDate(day.day)} · {money(day.amount)}
                                    </div>
                                </div>
                            ))}
                        </div>
                    </Card>
                )}

                <Card>
                    <CardHeader
                        title={t('Needs attention')}
                        description={
                            stats.pending_orders > 0
                                ? t(':count pending order(s)', { count: stats.pending_orders })
                                : undefined
                        }
                    />
                    {attention.length === 0 ? (
                        <Empty title={t('All clear')} description={t('Nothing is waiting on you.')} />
                    ) : (
                        <ul className="divide-y divide-slate-100">
                            {attention.map((item) => (
                                <li key={`${item.kind}-${item.id}`}>
                                    <Link
                                        href={
                                            item.kind === 'domain'
                                                ? `/admin/domains/${item.uuid}`
                                                : `/admin/services/${item.uuid}`
                                        }
                                        className="block px-5 py-3 hover:bg-slate-50"
                                    >
                                        <p className="text-xs font-semibold text-amber-700">
                                            {t(ATTENTION_LABEL[item.kind])}
                                        </p>
                                        <p className="text-sm font-medium">{item.title}</p>
                                        <p className="text-xs text-ink-500">
                                            {item.client}
                                            {item.note ? ` · ${item.note}` : ''}
                                        </p>
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    )}
                </Card>

                <Card className="xl:col-span-2">
                    <CardHeader
                        title={t('Recent orders')}
                        actions={
                            <Link href="/admin/orders" className="text-sm font-semibold text-brand-600">
                                {t('View all')}
                            </Link>
                        }
                    />
                    <OrdersTable orders={orders} />
                </Card>

                <Card>
                    <CardHeader title={t('Activity')} />
                    <ul className="divide-y divide-slate-100">
                        {activity.map((item) => (
                            <li key={item.id} className="px-5 py-3 text-sm">
                                <p>{item.description}</p>
                                <p className="text-xs text-ink-500">
                                    {item.client ? `${item.client} · ` : ''}
                                    {formatDateTime(item.created_at)}
                                </p>
                            </li>
                        ))}
                    </ul>
                </Card>
            </div>
        </AdminLayout>
    );
}

export function OrdersTable({ orders }: { orders: OrderRow[] }) {
    const t = useT();
    const money = useMoney();
    if (orders.length === 0) return <Empty title={t('No orders yet')} />;

    return (
        <Table>
            <thead>
                <tr>
                    <Th>{t('Order')}</Th>
                    <Th>{t('Client')}</Th>
                    <Th>{t('Date')}</Th>
                    <Th>{t('Total')}</Th>
                    <Th>{t('Payment')}</Th>
                    <Th>{t('Status')}</Th>
                </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
                {orders.map((order) => (
                    <tr key={order.id} className="hover:bg-slate-50">
                        <Td>
                            <Link href={`/admin/orders/${order.uuid}`} className="font-semibold hover:text-brand-700">
                                {order.number}
                            </Link>
                        </Td>
                        <Td>
                            <Link href={`/admin/clients/${order.user_uuid}`} className="hover:text-brand-700">
                                {order.client}
                            </Link>
                        </Td>
                        <Td>{formatDate(order.created_at)}</Td>
                        <Td>{money(order.total)}</Td>
                        <Td>
                            {order.invoice_status ? <StatusBadge status={order.invoice_status} /> : '—'}
                            <p className="text-xs text-ink-500 capitalize">{order.payment_method}</p>
                        </Td>
                        <Td>
                            <StatusBadge status={order.status} />
                        </Td>
                    </tr>
                ))}
            </tbody>
        </Table>
    );
}
