import { Head, Link } from '@inertiajs/react';

import ListFilters from '@/components/ListFilters';
import { ButtonLink, Card, Empty, PageHeader, Pagination, StatusBadge, Table, Td, Th } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useCan } from '@/lib/access';
import { formatDate, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Meta } from '@/types';

type Row = {
    id: number;
    uuid: string;
    number: string;
    client: string;
    user_id: number;
    user_uuid: string;
    status: string;
    issue_date: string;
    due_date: string;
    total: number;
    amount_paid: number;
};

export default function Index({ invoices, meta }: { invoices: Row[]; meta: Meta }) {
    const t = useT();
    const can = useCan();
    const money = useMoney();

    return (
        <AdminLayout>
            <Head title={t('Invoices')} />
            <PageHeader
                title={t('Invoices')}
                actions={
                    can('invoices.manage') && <ButtonLink href="/admin/invoices/create">{t('New invoice')}</ButtonLink>
                }
            />
            <Card>
                <ListFilters
                    path="/admin/invoices"
                    meta={meta}
                    statuses={['unpaid', 'overdue', 'paid', 'cancelled', 'refunded']}
                />
                {invoices.length === 0 ? (
                    <Empty title={t('No invoices found')} />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Invoice')}</Th>
                                <Th>{t('Client')}</Th>
                                <Th>{t('Issued')}</Th>
                                <Th>{t('Due')}</Th>
                                <Th>{t('Total')}</Th>
                                <Th>{t('Status')}</Th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {invoices.map((invoice) => (
                                <tr key={invoice.id} className="hover:bg-slate-50">
                                    <Td>
                                        <Link
                                            href={`/admin/invoices/${invoice.uuid}`}
                                            className="font-semibold hover:text-brand-700"
                                        >
                                            {invoice.number}
                                        </Link>
                                    </Td>
                                    <Td>
                                        <Link
                                            href={`/admin/clients/${invoice.user_uuid}`}
                                            className="hover:text-brand-700"
                                        >
                                            {invoice.client}
                                        </Link>
                                    </Td>
                                    <Td>{formatDate(invoice.issue_date)}</Td>
                                    <Td>{formatDate(invoice.due_date)}</Td>
                                    <Td>
                                        {money(invoice.total)}
                                        {invoice.amount_paid > 0 && invoice.amount_paid < invoice.total && (
                                            <p className="text-xs text-ink-500">
                                                {t(':amount paid', { amount: money(invoice.amount_paid) })}
                                            </p>
                                        )}
                                    </Td>
                                    <Td>
                                        <StatusBadge status={invoice.status} />
                                    </Td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
                <Pagination meta={meta} path="/admin/invoices" />
            </Card>
        </AdminLayout>
    );
}
