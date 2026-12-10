import { Head, Link } from '@inertiajs/react';

import ListFilters from '@/components/ListFilters';
import { Card, Empty, PageHeader, Pagination, StatusBadge, Table, Td, Th } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { cycleAdjective, formatDate, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Meta } from '@/types';

type Row = {
    id: number;
    uuid: string;
    product: string;
    kind: string;
    client: string;
    user_id: number;
    user_uuid: string;
    domain: string | null;
    status: string;
    billing_cycle: string;
    recurring_amount: number;
    next_due_date: string | null;
    cancel_requested: boolean;
};

export default function Index({ services, meta }: { services: Row[]; meta: Meta }) {
    const t = useT();
    const money = useMoney();

    return (
        <AdminLayout>
            <Head title={t('Services')} />
            <PageHeader title={t('Services')} />
            <Card>
                <ListFilters
                    path="/admin/services"
                    meta={meta}
                    statuses={['pending', 'active', 'suspended', 'terminated', 'cancelled']}
                />
                {services.length === 0 ? (
                    <Empty title={t('No services found')} />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Service')}</Th>
                                <Th>{t('Client')}</Th>
                                <Th>{t('Price')}</Th>
                                <Th>{t('Next due')}</Th>
                                <Th>{t('Status')}</Th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {services.map((service) => (
                                <tr key={service.id} className="hover:bg-slate-50">
                                    <Td>
                                        <Link
                                            href={`/admin/services/${service.uuid}`}
                                            className="font-semibold hover:text-brand-700"
                                        >
                                            {service.product}
                                        </Link>
                                        <p className="text-xs text-ink-500">{service.domain ?? `#${service.id}`}</p>
                                    </Td>
                                    <Td>
                                        <Link
                                            href={`/admin/clients/${service.user_uuid}`}
                                            className="hover:text-brand-700"
                                        >
                                            {service.client}
                                        </Link>
                                    </Td>
                                    <Td>
                                        {money(service.recurring_amount)}
                                        <p className="text-xs text-ink-500">{cycleAdjective(service.billing_cycle)}</p>
                                    </Td>
                                    <Td>{formatDate(service.next_due_date)}</Td>
                                    <Td>
                                        <div className="flex flex-wrap gap-1">
                                            <StatusBadge status={service.status} />
                                            {service.cancel_requested && (
                                                <StatusBadge
                                                    status="cancel requested"
                                                    className="bg-rose-50 text-rose-700"
                                                />
                                            )}
                                        </div>
                                    </Td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
                <Pagination meta={meta} path="/admin/services" />
            </Card>
        </AdminLayout>
    );
}
