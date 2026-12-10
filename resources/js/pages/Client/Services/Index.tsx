import { Head } from '@inertiajs/react';

import { ServicesTable } from '@/components/Tables';
import { ButtonLink, Card, PageHeader } from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { useT } from '@/lib/i18n';
import type { ServiceRow } from '@/types';

export default function Index({ services }: { services: ServiceRow[] }) {
    const t = useT();

    return (
        <ClientLayout>
            <Head title={t('Services')} />
            <PageHeader
                title={t('Services')}
                description={t('Your hosting accounts and servers.')}
                actions={<ButtonLink href="/">{t('Order new service')}</ButtonLink>}
            />
            <Card>
                <ServicesTable services={services} base="/client" />
            </Card>
        </ClientLayout>
    );
}
