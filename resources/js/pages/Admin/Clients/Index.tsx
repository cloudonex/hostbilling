import { Head, Link } from '@inertiajs/react';

import ListFilters from '@/components/ListFilters';
import { ButtonLink, Card, Empty, PageHeader, Pagination, StatusBadge, Table, Td, Th } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDate, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Meta } from '@/types';

type ClientRow = {
    id: number;
    uuid: string;
    name: string;
    email: string;
    company: string | null;
    status: string;
    role: string;
    credit: number;
    services: number;
    unpaid: number;
    created_at: string;
};

export default function Index({ clients, meta }: { clients: ClientRow[]; meta: Meta }) {
    const t = useT();
    const money = useMoney();

    return (
        <AdminLayout>
            <Head title={t('Clients')} />
            <PageHeader
                title={t('Clients')}
                actions={<ButtonLink href="/admin/clients/create">{t('Add client')}</ButtonLink>}
            />
            <Card>
                <ListFilters path="/admin/clients" meta={meta} statuses={['active', 'inactive', 'closed', 'admin']} />
                {clients.length === 0 ? (
                    <Empty title={t('No clients found')} />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Client')}</Th>
                                <Th>{t('Services')}</Th>
                                <Th>{t('Unpaid')}</Th>
                                <Th>{t('Credit')}</Th>
                                <Th>{t('Since')}</Th>
                                <Th>{t('Status')}</Th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {clients.map((client) => (
                                <tr key={client.id} className="hover:bg-slate-50">
                                    <Td>
                                        <Link
                                            href={`/admin/clients/${client.uuid}`}
                                            className="font-semibold hover:text-brand-700"
                                        >
                                            {client.name}
                                        </Link>
                                        <p className="text-xs text-ink-500">
                                            {client.email}
                                            {client.company ? ` · ${client.company}` : ''}
                                        </p>
                                    </Td>
                                    <Td>{client.services}</Td>
                                    <Td className={client.unpaid > 0 ? 'font-semibold text-amber-700' : ''}>
                                        {money(client.unpaid)}
                                    </Td>
                                    <Td>{money(client.credit)}</Td>
                                    <Td>{formatDate(client.created_at)}</Td>
                                    <Td>
                                        <div className="flex gap-1">
                                            <StatusBadge status={client.status} />
                                            {client.role === 'admin' && (
                                                <StatusBadge status="admin" className="bg-brand-50 text-brand-700" />
                                            )}
                                        </div>
                                    </Td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
                <Pagination meta={meta} path="/admin/clients" />
            </Card>
        </AdminLayout>
    );
}
