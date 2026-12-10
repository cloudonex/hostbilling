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
    subject: string;
    client: string | null;
    status: string;
    valid_until: string;
    total: number;
};

export default function Index({ quotes, meta }: { quotes: Row[]; meta: Meta }) {
    const t = useT();
    const can = useCan();
    const money = useMoney();

    return (
        <AdminLayout>
            <Head title={t('Quotes')} />
            <PageHeader
                title={t('Quotes')}
                actions={can('quotes.manage') && <ButtonLink href="/admin/quotes/create">{t('New quote')}</ButtonLink>}
            />
            <Card>
                <ListFilters
                    path="/admin/quotes"
                    meta={meta}
                    statuses={['draft', 'sent', 'accepted', 'declined', 'invoiced']}
                    search={false}
                />
                {quotes.length === 0 ? (
                    <Empty title={t('No quotes yet')} />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Quote')}</Th>
                                <Th>{t('Client')}</Th>
                                <Th>{t('Valid until')}</Th>
                                <Th>{t('Total')}</Th>
                                <Th>{t('Status')}</Th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {quotes.map((quote) => (
                                <tr key={quote.id} className="hover:bg-slate-50">
                                    <Td>
                                        <Link
                                            href={`/admin/quotes/${quote.uuid}`}
                                            className="font-semibold hover:text-brand-700"
                                        >
                                            {quote.number}
                                        </Link>
                                        <p className="text-xs text-ink-500">{quote.subject}</p>
                                    </Td>
                                    <Td>{quote.client ?? '—'}</Td>
                                    <Td>{formatDate(quote.valid_until)}</Td>
                                    <Td>{money(quote.total)}</Td>
                                    <Td>
                                        <StatusBadge status={quote.status} />
                                    </Td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
                <Pagination meta={meta} path="/admin/quotes" />
            </Card>
        </AdminLayout>
    );
}
