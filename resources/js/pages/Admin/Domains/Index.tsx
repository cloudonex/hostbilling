import { Head, Link } from '@inertiajs/react';

import ListFilters from '@/components/ListFilters';
import { ButtonLink, Card, Empty, PageHeader, Pagination, StatusBadge, Table, Td, Th } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useCan } from '@/lib/access';
import { cycleAdjective, formatDate, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Meta } from '@/types';

type Row = {
    id: number;
    uuid: string;
    name: string;
    client: string;
    user_id: number;
    user_uuid: string;
    kind: string;
    registrar: string;
    status: string;
    expiry_date: string | null;
    next_due_date: string | null;
    billing_cycle: string;
    recurring_amount: number;
};

export default function Index({ domains, meta }: { domains: Row[]; meta: Meta }) {
    const t = useT();
    const can = useCan();
    const money = useMoney();
    const soon = Date.now() + 30 * 86_400_000;

    return (
        <AdminLayout>
            <Head title={t('Domains')} />
            <PageHeader
                title={t('Domains')}
                description={t('Registered, transferred and manually tracked domains.')}
                actions={
                    can('domains.manage') && <ButtonLink href="/admin/domains/create">{t('Add domain')}</ButtonLink>
                }
            />
            <Card>
                <ListFilters
                    path="/admin/domains"
                    meta={meta}
                    statuses={['pending', 'active', 'expired', 'cancelled', 'transferred_away']}
                />
                {domains.length === 0 ? (
                    <Empty title={t('No domains found')} />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Domain')}</Th>
                                <Th>{t('Client')}</Th>
                                <Th>{t('Registrar')}</Th>
                                <Th>{t('Expires')}</Th>
                                <Th>{t('Billing')}</Th>
                                <Th>{t('Status')}</Th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {domains.map((domain) => {
                                const expiring = domain.expiry_date && new Date(domain.expiry_date).getTime() < soon;
                                return (
                                    <tr key={domain.id} className="hover:bg-slate-50">
                                        <Td>
                                            <Link
                                                href={`/admin/domains/${domain.uuid}`}
                                                className="font-semibold hover:text-brand-700"
                                            >
                                                {domain.name}
                                            </Link>
                                            <p className="text-xs text-ink-500 capitalize">{domain.kind}</p>
                                        </Td>
                                        <Td>
                                            <Link
                                                href={`/admin/clients/${domain.user_uuid}`}
                                                className="hover:text-brand-700"
                                            >
                                                {domain.client}
                                            </Link>
                                        </Td>
                                        <Td className="capitalize">{domain.registrar}</Td>
                                        <Td className={expiring ? 'font-semibold text-amber-700' : ''}>
                                            {formatDate(domain.expiry_date)}
                                        </Td>
                                        <Td>
                                            {money(domain.recurring_amount)}
                                            <p className="text-xs text-ink-500">
                                                {cycleAdjective(domain.billing_cycle)} ·{' '}
                                                {t('due :date', { date: formatDate(domain.next_due_date) })}
                                            </p>
                                        </Td>
                                        <Td>
                                            <StatusBadge status={domain.status} />
                                        </Td>
                                    </tr>
                                );
                            })}
                        </tbody>
                    </Table>
                )}
                <Pagination meta={meta} path="/admin/domains" />
            </Card>
        </AdminLayout>
    );
}
