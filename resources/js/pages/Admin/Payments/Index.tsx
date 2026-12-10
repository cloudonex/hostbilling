import { Head, Link } from '@inertiajs/react';

import ListFilters from '@/components/ListFilters';
import { Card, Empty, PageHeader, Pagination, Table, Td, Th } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDateTime, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Meta } from '@/types';

type Row = {
    id: number;
    invoice_id: number | null;
    invoice_uuid: string | null;
    invoice_number: string | null;
    client: string;
    gateway: string;
    reference: string | null;
    amount: number;
    fee: number;
    created_at: string;
};

export default function Index({ payments, meta }: { payments: Row[]; meta: Meta }) {
    const t = useT();
    const money = useMoney();

    return (
        <AdminLayout>
            <Head title={t('Payments')} />
            <PageHeader title={t('Payments')} description={t('Every transaction recorded against an invoice.')} />
            <Card>
                <ListFilters path="/admin/payments" meta={meta} statuses={[]} />
                {payments.length === 0 ? (
                    <Empty title={t('No payments yet')} />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Date')}</Th>
                                <Th>{t('Client')}</Th>
                                <Th>{t('Invoice')}</Th>
                                <Th>{t('Method')}</Th>
                                <Th>{t('Reference')}</Th>
                                <Th className="text-end">{t('Amount')}</Th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {payments.map((payment) => (
                                <tr key={payment.id}>
                                    <Td>{formatDateTime(payment.created_at)}</Td>
                                    <Td>{payment.client}</Td>
                                    <Td>
                                        {payment.invoice_id ? (
                                            <Link
                                                href={`/admin/invoices/${payment.invoice_uuid}`}
                                                className="font-semibold hover:text-brand-700"
                                            >
                                                {payment.invoice_number}
                                            </Link>
                                        ) : (
                                            '—'
                                        )}
                                    </Td>
                                    <Td className="capitalize">{payment.gateway}</Td>
                                    <Td className="font-mono text-xs">{payment.reference}</Td>
                                    <Td className="text-end font-semibold">
                                        {money(payment.amount)}
                                        {payment.fee > 0 && (
                                            <p className="text-xs font-normal text-ink-500">
                                                {t('fee :amount', { amount: money(payment.fee) })}
                                            </p>
                                        )}
                                    </Td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
                <Pagination meta={meta} path="/admin/payments" />
            </Card>
        </AdminLayout>
    );
}
