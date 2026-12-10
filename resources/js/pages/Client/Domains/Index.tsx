import { Head } from '@inertiajs/react';

import { DomainsTable } from '@/components/Tables';
import { ButtonLink, Card, PageHeader } from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { useT } from '@/lib/i18n';
import type { DomainRow } from '@/types';

export default function Index({ domains }: { domains: DomainRow[] }) {
    const t = useT();

    return (
        <ClientLayout>
            <Head title={t('Domains')} />
            <PageHeader
                title={t('Domains')}
                description={t('Renewals, nameservers and transfer codes.')}
                actions={<ButtonLink href="/domains">{t('Register a domain')}</ButtonLink>}
            />
            <Card>
                <DomainsTable domains={domains} base="/client" />
            </Card>
        </ClientLayout>
    );
}
