import { Head, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import { DomainsTable, InvoicesTable, ServicesTable } from '@/components/Tables';
import { Button, ButtonLink, Card, CardHeader, Field, Input, Modal, PageHeader, StatusBadge } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useCan } from '@/lib/access';
import { formatDate, formatDateTime, toCents, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { ClientProfile } from '@/pages/Admin/Clients/Form';
import type { DomainRow, InvoiceRow, ServiceRow } from '@/types';

type Activity = { id: number; action: string; description: string; created_at: string };

export default function Show({
    client,
    services,
    domains,
    invoices,
    activity,
}: {
    client: ClientProfile;
    services: ServiceRow[];
    domains: DomainRow[];
    invoices: InvoiceRow[];
    activity: Activity[];
}) {
    const t = useT();
    const can = useCan();
    const money = useMoney();
    const [crediting, setCrediting] = useState(false);
    const credit = useForm({ amount: '', description: '' });
    const address = [
        client.address1,
        client.address2,
        [client.city, client.state, client.postcode].filter(Boolean).join(', '),
        client.country,
    ].filter(Boolean);

    function submitCredit(event: FormEvent) {
        event.preventDefault();
        credit.transform((data) => ({ ...data, amount: toCents(data.amount) }));
        credit.post(`/admin/clients/${client.uuid}/credit`, {
            onSuccess: () => {
                setCrediting(false);
                credit.reset();
            },
        });
    }

    return (
        <AdminLayout>
            <Head title={client.name} />
            <PageHeader
                title={
                    <span className="flex items-center gap-3">
                        {client.name} <StatusBadge status={client.status} />
                    </span>
                }
                description={t(':email · client since :date', {
                    email: client.email,
                    date: formatDate(client.created_at),
                })}
                actions={
                    <>
                        {can('clients.manage') && (
                            <ButtonLink href={`/admin/clients/${client.uuid}/edit`} variant="secondary">
                                {t('Edit')}
                            </ButtonLink>
                        )}
                        {can('domains.manage') && (
                            <ButtonLink href={`/admin/domains/create?client=${client.uuid}`} variant="secondary">
                                {t('Add domain')}
                            </ButtonLink>
                        )}
                        {can('clients.impersonate') && (
                            <Button
                                variant="secondary"
                                onClick={() => router.post(`/admin/clients/${client.uuid}/impersonation`)}
                            >
                                {t('Log in as client')}
                            </Button>
                        )}
                        {can('tickets.manage') && (
                            <ButtonLink href={`/admin/tickets/create?client=${client.uuid}`} variant="secondary">
                                {t('Open ticket')}
                            </ButtonLink>
                        )}
                        {can('invoices.manage') && (
                            <ButtonLink href={`/admin/invoices/create?client=${client.uuid}`}>
                                {t('New invoice')}
                            </ButtonLink>
                        )}
                    </>
                }
            />

            <div className="grid gap-6 xl:grid-cols-3">
                <div className="space-y-6 xl:col-span-2">
                    <Card>
                        <CardHeader title={t('Services')} />
                        <ServicesTable services={services} base="/admin" />
                    </Card>
                    <Card>
                        <CardHeader title={t('Domains')} />
                        <DomainsTable domains={domains} base="/admin" />
                    </Card>
                    <Card>
                        <CardHeader title={t('Invoices')} />
                        <InvoicesTable invoices={invoices} base="/admin" />
                    </Card>
                </div>
                <div className="space-y-6">
                    <Card className="p-5">
                        <p className="text-xs font-semibold tracking-wide text-ink-500 uppercase">
                            {t('Account credit')}
                        </p>
                        <p className="mt-1 text-2xl font-bold">{money(client.credit)}</p>
                        {can('clients.manage') && (
                            <Button variant="secondary" size="sm" className="mt-3" onClick={() => setCrediting(true)}>
                                {t('Adjust credit')}
                            </Button>
                        )}
                    </Card>
                    <Card className="p-5 text-sm">
                        <p className="text-xs font-semibold tracking-wide text-ink-500 uppercase">{t('Contact')}</p>
                        {client.company && <p className="mt-2 font-semibold">{client.company}</p>}
                        {address.map((line, index) => (
                            <p key={index}>{line}</p>
                        ))}
                        {client.phone && <p className="mt-2">{client.phone}</p>}
                        {client.admin_notes && (
                            <div className="mt-4 rounded-lg bg-amber-50 p-3 text-amber-900">
                                <p className="text-xs font-semibold uppercase">{t('Notes')}</p>
                                <p className="mt-1 whitespace-pre-line">{client.admin_notes}</p>
                            </div>
                        )}
                    </Card>
                    <Card>
                        <CardHeader title={t('Activity')} />
                        <ul className="divide-y divide-slate-100">
                            {activity.length === 0 && (
                                <li className="px-5 py-4 text-sm text-ink-500">{t('No activity yet.')}</li>
                            )}
                            {activity.map((item) => (
                                <li key={item.id} className="px-5 py-3 text-sm">
                                    <p>{item.description}</p>
                                    <p className="text-xs text-ink-500">{formatDateTime(item.created_at)}</p>
                                </li>
                            ))}
                        </ul>
                    </Card>
                </div>
            </div>

            <Modal open={crediting} onClose={() => setCrediting(false)} title={t('Adjust credit')}>
                <form onSubmit={submitCredit} className="space-y-4">
                    <Field
                        label={t('Amount')}
                        hint={t('Use a negative amount to remove credit.')}
                        error={credit.errors.amount}
                    >
                        <Input
                            inputMode="decimal"
                            value={credit.data.amount}
                            onChange={(e) => credit.setData('amount', e.target.value)}
                        />
                    </Field>
                    <Field label={t('Reason')} error={credit.errors.description}>
                        <Input
                            value={credit.data.description}
                            onChange={(e) => credit.setData('description', e.target.value)}
                        />
                    </Field>
                    <Button type="submit" className="w-full" disabled={credit.processing}>
                        {t('Save')}
                    </Button>
                </form>
            </Modal>
        </AdminLayout>
    );
}
