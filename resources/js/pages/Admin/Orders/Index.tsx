import { Head } from '@inertiajs/react';

import ListFilters from '@/components/ListFilters';
import { Card, PageHeader, Pagination } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';
import { type OrderRow, OrdersTable } from '@/pages/Admin/Dashboard';
import type { Meta } from '@/types';

export default function Index({ orders, meta }: { orders: OrderRow[]; meta: Meta }) {
    const t = useT();

    return (
        <AdminLayout>
            <Head title={t('Orders')} />
            <PageHeader title={t('Orders')} />
            <Card>
                <ListFilters
                    path="/admin/orders"
                    meta={meta}
                    statuses={['pending', 'active', 'cancelled', 'fraud']}
                    search={false}
                />
                <OrdersTable orders={orders} />
                <Pagination meta={meta} path="/admin/orders" />
            </Card>
        </AdminLayout>
    );
}
