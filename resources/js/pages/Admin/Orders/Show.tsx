import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import ActivationForm from '@/components/ActivationForm';
import { Button, ButtonLink, Card, CardHeader, Modal, PageHeader, StatusBadge, Table, Td, Th } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { cycleAdjective, formatDate, formatDateTime, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Domain, Invoice, ServerOption } from '@/types';

type Order = {
    id: number;
    uuid: string;
    number: string;
    user_id: number;
    status: string;
    coupon_code: string | null;
    subtotal: number;
    discount: number;
    tax: number;
    total: number;
    invoice_id: number | null;
    payment_method: string | null;
    ip_address: string | null;
    notes: string | null;
    created_at: string;
};
type OrderService = {
    id: number;
    uuid: string;
    product: string;
    module: string;
    auto_setup: boolean;
    domain: string | null;
    status: string;
    billing_cycle: string;
    first_amount: number;
    recurring_amount: number;
    options: Record<string, string>;
    server_id: number | null;
};

type Props = {
    order: Order;
    client: { id: number; uuid: string; name: string; email: string; company: string | null };
    services: OrderService[];
    domains: Domain[];
    invoice: Invoice | null;
    servers: ServerOption[];
};

export default function Show({ order, client, services, domains, invoice, servers }: Props) {
    const t = useT();
    const money = useMoney();
    const [activating, setActivating] = useState<OrderService | null>(null);
    const pending =
        services.some((service) => service.status === 'pending') ||
        domains.some((domain) => domain.status === 'pending');

    return (
        <AdminLayout>
            <Head title={t('Order :number', { number: order.number })} />
            <Link href="/admin/orders" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                {t('← Orders')}
            </Link>
            <PageHeader
                title={
                    <span className="flex items-center gap-3">
                        {t('Order :number', { number: order.number })} <StatusBadge status={order.status} />
                    </span>
                }
                description={
                    order.ip_address
                        ? t('Placed :date from :ip', { date: formatDateTime(order.created_at), ip: order.ip_address })
                        : t('Placed :date', { date: formatDateTime(order.created_at) })
                }
                actions={
                    order.status === 'pending' && (
                        <>
                            <Button
                                variant="secondary"
                                onClick={() =>
                                    confirm(
                                        t('Mark this order as fraud? Pending items and the invoice will be cancelled.'),
                                    ) && router.post(`/admin/orders/${order.uuid}/cancellation`, { status: 'fraud' })
                                }
                            >
                                {t('Fraud')}
                            </Button>
                            <Button
                                variant="secondary"
                                onClick={() =>
                                    confirm(t('Cancel this order?')) &&
                                    router.post(`/admin/orders/${order.uuid}/cancellation`, { status: 'cancelled' })
                                }
                            >
                                {t('Cancel')}
                            </Button>
                            {pending && (
                                <Button onClick={() => router.post(`/admin/orders/${order.uuid}/acceptance`)}>
                                    {t('Accept order')}
                                </Button>
                            )}
                        </>
                    )
                }
            />

            {invoice && invoice.status !== 'paid' && order.status === 'pending' && (
                <div className="mb-6 rounded-2xl border border-amber-200 bg-amber-50 px-5 py-4 text-sm text-amber-900">
                    {t('The invoice for this order is')} <strong>{t.message(invoice.status)}</strong>.{' '}
                    {t(
                        'You can still accept it (for example after receiving a bank transfer — record the payment on the invoice first).',
                    )}
                </div>
            )}

            <div className="grid gap-6 xl:grid-cols-3">
                <div className="space-y-6 xl:col-span-2">
                    <Card>
                        <CardHeader title={t('Services')} />
                        <Table>
                            <thead>
                                <tr>
                                    <Th>{t('Product')}</Th>
                                    <Th>{t('Billing')}</Th>
                                    <Th>{t('Status')}</Th>
                                    <Th />
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100">
                                {services.map((service) => (
                                    <tr key={service.id}>
                                        <Td>
                                            <Link
                                                href={`/admin/services/${service.uuid}`}
                                                className="font-semibold hover:text-brand-700"
                                            >
                                                {service.product}
                                            </Link>
                                            <p className="text-xs text-ink-500">
                                                {service.domain ?? t('No domain')} ·{' '}
                                                {service.module === 'manual'
                                                    ? t('Manual setup')
                                                    : `${service.module}${service.auto_setup ? ` ${t('(auto)')}` : ''}`}
                                            </p>
                                        </Td>
                                        <Td>
                                            {money(service.first_amount)}
                                            <p className="text-xs text-ink-500">
                                                {t('then :amount :cycle', {
                                                    amount: money(service.recurring_amount),
                                                    cycle: cycleAdjective(service.billing_cycle).toLowerCase(),
                                                })}
                                            </p>
                                        </Td>
                                        <Td>
                                            <StatusBadge status={service.status} />
                                        </Td>
                                        <Td className="text-end">
                                            {service.status === 'pending' && (
                                                <Button
                                                    size="sm"
                                                    variant="secondary"
                                                    onClick={() => setActivating(service)}
                                                >
                                                    {t('Activate manually')}
                                                </Button>
                                            )}
                                        </Td>
                                    </tr>
                                ))}
                            </tbody>
                        </Table>
                    </Card>
                    {domains.length > 0 && (
                        <Card>
                            <CardHeader
                                title={t('Domains')}
                                description={t(
                                    'Accepting the order marks pending domains active. Register them at your registrar first.',
                                )}
                            />
                            <Table>
                                <thead>
                                    <tr>
                                        <Th>{t('Domain')}</Th>
                                        <Th>{t('Type')}</Th>
                                        <Th>{t('Years')}</Th>
                                        <Th>{t('Amount')}</Th>
                                        <Th>{t('Status')}</Th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-slate-100">
                                    {domains.map((domain) => (
                                        <tr key={domain.id}>
                                            <Td>
                                                <Link
                                                    href={`/admin/domains/${domain.uuid}`}
                                                    className="font-semibold hover:text-brand-700"
                                                >
                                                    {domain.name}
                                                </Link>
                                            </Td>
                                            <Td className="capitalize">{domain.kind}</Td>
                                            <Td>{domain.years}</Td>
                                            <Td>{money(domain.first_amount)}</Td>
                                            <Td>
                                                <StatusBadge status={domain.status} />
                                            </Td>
                                        </tr>
                                    ))}
                                </tbody>
                            </Table>
                        </Card>
                    )}
                </div>
                <div className="space-y-6">
                    <Card className="p-5 text-sm">
                        <p className="text-xs font-semibold tracking-wide text-ink-500 uppercase">{t('Client')}</p>
                        <Link
                            href={`/admin/clients/${client.uuid}`}
                            className="mt-1 block font-semibold hover:text-brand-700"
                        >
                            {client.name}
                        </Link>
                        <p className="text-ink-500">{client.email}</p>
                        {client.company && <p className="text-ink-500">{client.company}</p>}
                    </Card>
                    <Card className="space-y-2 p-5 text-sm">
                        <div className="flex justify-between">
                            <span className="text-ink-500">{t('Subtotal')}</span>
                            <span>{money(order.subtotal)}</span>
                        </div>
                        {order.discount > 0 && (
                            <div className="flex justify-between">
                                <span className="text-ink-500">
                                    {t('Discount')} {order.coupon_code && `(${order.coupon_code})`}
                                </span>
                                <span>-{money(order.discount)}</span>
                            </div>
                        )}
                        {order.tax > 0 && (
                            <div className="flex justify-between">
                                <span className="text-ink-500">{t('Tax')}</span>
                                <span>{money(order.tax)}</span>
                            </div>
                        )}
                        <div className="flex justify-between border-t border-slate-100 pt-2 font-bold">
                            <span>{t('Total')}</span>
                            <span>{money(order.total)}</span>
                        </div>
                        <p className="pt-2 text-ink-500 capitalize">
                            {t('Payment method: :method', { method: order.payment_method ?? '—' })}
                        </p>
                    </Card>
                    {invoice && (
                        <Card className="p-5 text-sm">
                            <div className="flex items-center justify-between">
                                <p className="font-semibold">{t('Invoice :number', { number: invoice.number })}</p>
                                <StatusBadge status={invoice.status} />
                            </div>
                            <p className="mt-1 text-ink-500">
                                {t('Due :date', { date: formatDate(invoice.due_date) })}
                            </p>
                            <ButtonLink
                                href={`/admin/invoices/${invoice.uuid}`}
                                variant="secondary"
                                size="sm"
                                className="mt-3"
                            >
                                {t('Open invoice')}
                            </ButtonLink>
                        </Card>
                    )}
                </div>
            </div>

            <Modal
                open={activating !== null}
                onClose={() => setActivating(null)}
                title={t('Activate :name', { name: activating?.product ?? '' })}
                wide
            >
                {activating && (
                    <ActivationForm
                        serviceKey={activating.uuid}
                        servers={servers}
                        serverId={activating.server_id}
                        onDone={() => setActivating(null)}
                    />
                )}
            </Modal>
        </AdminLayout>
    );
}
