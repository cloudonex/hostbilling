import { Head, Link, usePage } from '@inertiajs/react';

import { DomainsTable, InvoicesTable, ServicesTable } from '@/components/Tables';
import { ButtonLink, Card, CardHeader, PageHeader, Stat } from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { DomainRow, InvoiceRow, ServiceRow, SharedProps } from '@/types';

type Stats = { services: number; domains: number; due: number; quotes: number; credit: number };

export default function Dashboard({
    stats,
    services,
    invoices,
    domains,
}: {
    stats: Stats;
    services: ServiceRow[];
    invoices: InvoiceRow[];
    domains: DomainRow[];
}) {
    const t = useT();
    const money = useMoney();
    const { auth, features } = usePage<SharedProps>().props;

    return (
        <ClientLayout>
            <Head title={t('Dashboard')} />
            <PageHeader
                title={t('Hi :name 👋', { name: auth.user?.name.split(' ')[0] ?? t('there') })}
                description={t("Here's what's happening with your account.")}
                actions={<ButtonLink href="/">{t('Order new service')}</ButtonLink>}
            />

            {stats.due > 0 && (
                <div className="mb-6 flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-amber-200 bg-amber-50 px-5 py-4">
                    <p className="text-sm text-amber-900">
                        {t('You have')} <strong>{money(stats.due)}</strong>{' '}
                        {t('in unpaid invoices. Pay now to avoid service interruption.')}
                    </p>
                    {invoices[0] && (
                        <ButtonLink href={`/client/invoices/${invoices[0].uuid}`} size="sm">
                            {t('Pay invoice')}
                        </ButtonLink>
                    )}
                </div>
            )}

            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <Stat label={t('Active services')} value={stats.services} />
                <Stat label={t('Active domains')} value={stats.domains} />
                <Stat label={t('Amount due')} value={money(stats.due)} tone={stats.due > 0 ? 'warn' : 'default'} />
                <Stat
                    label={t('Account credit')}
                    value={money(stats.credit)}
                    tone={stats.credit > 0 ? 'good' : 'default'}
                />
            </div>

            {features.quotes && stats.quotes > 0 && (
                <p className="mt-4 text-sm">
                    {stats.quotes === 1
                        ? t('You have 1 quote awaiting your response.')
                        : t('You have :count quotes awaiting your response.', { count: stats.quotes })}{' '}
                    <Link href="/client/quotes" className="font-semibold text-brand-600">
                        {t('Review →')}
                    </Link>
                </p>
            )}

            <div className="mt-6 grid gap-6 xl:grid-cols-2">
                <Card>
                    <CardHeader
                        title={t('Your services')}
                        actions={
                            <Link href="/client/services" className="text-sm font-semibold text-brand-600">
                                {t('View all')}
                            </Link>
                        }
                    />
                    <ServicesTable services={services} base="/client" />
                </Card>
                <Card>
                    <CardHeader
                        title={t('Unpaid invoices')}
                        actions={
                            <Link href="/client/invoices" className="text-sm font-semibold text-brand-600">
                                {t('View all')}
                            </Link>
                        }
                    />
                    <InvoicesTable invoices={invoices} base="/client" />
                </Card>
                <Card className="xl:col-span-2">
                    <CardHeader
                        title={t('Domains')}
                        actions={
                            <Link href="/client/domains" className="text-sm font-semibold text-brand-600">
                                {t('View all')}
                            </Link>
                        }
                    />
                    <DomainsTable domains={domains} base="/client" />
                </Card>
            </div>
        </ClientLayout>
    );
}
