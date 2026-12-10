import { Head, Link, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import ActivationForm from '@/components/ActivationForm';
import { InvoicesTable } from '@/components/Tables';
import {
    Button,
    Card,
    CardHeader,
    Checkbox,
    Field,
    Input,
    Modal,
    PageHeader,
    Select,
    StatusBadge,
    Textarea,
} from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { cycleAdjective, formatDateTime, fromCents, toCents } from '@/lib/format';
import { tk, useT } from '@/lib/i18n';
import type { InvoiceRow, ServerOption, Service } from '@/types';

type Props = {
    service: Service;
    product: {
        id: number;
        name: string;
        module: string;
        kind: string;
        hosting: boolean;
        delivery: string;
        download_url: string | null;
    };
    client: { id: number; uuid: string; name: string; email: string };
    invoices: InvoiceRow[];
    password: string | null;
    license_key: string | null;
    license_stock: number;
    servers: ServerOption[];
    cycles: string[];
};

function ShowPage({
    service,
    product,
    client,
    invoices,
    password,
    license_key,
    license_stock,
    servers,
    cycles,
}: Props) {
    const t = useT();
    const [activating, setActivating] = useState(false);
    const automated = product.module !== 'manual';
    const hosting = product.hosting;
    const form = useForm({
        status: service.status,
        domain: service.domain ?? '',
        billing_cycle: service.billing_cycle,
        recurring_amount: fromCents(service.recurring_amount),
        next_due_date: service.next_due_date ?? '',
        server_id: service.server_id ? String(service.server_id) : '',
        username: service.username ?? '',
        password: '',
        dedicated_ip: service.dedicated_ip ?? '',
        access_details: service.access_details ?? '',
        admin_notes: service.admin_notes ?? '',
        license_key: '',
        quantity: String(service.quantity),
        clear_cancellation: false,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            recurring_amount: toCents(data.recurring_amount),
            next_due_date: data.next_due_date || null,
            server_id: data.server_id ? Number(data.server_id) : null,
            domain: data.domain || null,
            username: data.username || null,
            password: data.password || null,
            dedicated_ip: data.dedicated_ip || null,
            license_key: data.license_key || null,
            quantity: Number(data.quantity) || 1,
        }));
        form.put(`/admin/services/${service.uuid}`, { preserveScroll: true });
    }

    const command = (action: string, question?: string) => {
        if (question && !confirm(question)) return;
        const reason =
            action === 'suspend'
                ? (prompt(t('Suspension reason (shown to the client):'), t('Overdue on payment')) ?? undefined)
                : undefined;
        router.post(
            `/admin/services/${service.uuid}/commands`,
            { action, reason: reason ?? null },
            { preserveScroll: true },
        );
    };

    return (
        <AdminLayout>
            <Head title={`${product.name} #${service.id}`} />
            <Link href="/admin/services" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                {t('← Services')}
            </Link>
            <PageHeader
                title={
                    <span className="flex items-center gap-3">
                        {product.name} <StatusBadge status={service.status} />
                    </span>
                }
                description={
                    <>
                        {service.domain ?? t('Service #:id', { id: service.id })} ·{' '}
                        <Link href={`/admin/clients/${client.uuid}`} className="font-medium text-brand-600">
                            {client.name}
                        </Link>
                    </>
                }
                actions={
                    service.status === 'pending' && (
                        <Button onClick={() => setActivating(true)}>{t('Activate manually')}</Button>
                    )
                }
            />

            {service.cancel_requested_at && (
                <div className="mb-6 rounded-2xl border border-rose-200 bg-rose-50 px-5 py-4 text-sm text-rose-900">
                    <p className="font-semibold">
                        {t('Cancellation requested :date', { date: formatDateTime(service.cancel_requested_at) })}
                    </p>
                    {service.cancel_reason && <p className="mt-1">{service.cancel_reason}</p>}
                </div>
            )}

            {service.custom_fields.length > 0 && (
                <Card className="mb-6">
                    <CardHeader title={t('Order answers')} description={t('What the customer told us at checkout.')} />
                    <dl className="divide-y divide-slate-100">
                        {service.custom_fields.map((answer) => (
                            <div key={answer.label} className="grid gap-1 px-5 py-3 text-sm sm:grid-cols-3">
                                <dt className="font-medium text-ink-500">{answer.label}</dt>
                                <dd className="whitespace-pre-wrap sm:col-span-2">{answer.value}</dd>
                            </div>
                        ))}
                    </dl>
                </Card>
            )}

            <Card className="mb-6">
                <CardHeader
                    title={hosting ? t('Module commands') : t('Commands')}
                    description={
                        automated
                            ? t('Runs against :module', { module: product.module })
                            : hosting
                              ? t('Manual product: commands only change the status here. Do the work on your server.')
                              : product.delivery === 'license'
                                ? t("Licence keys are assigned from the product's pool (:count left).", {
                                      count: license_stock,
                                  })
                                : t('Commands change the status here and email the customer where it applies.')
                    }
                />
                <div className="flex flex-wrap gap-2 p-5">
                    {!hosting && product.delivery !== 'manual' && service.status === 'pending' && (
                        <Button
                            variant="secondary"
                            size="sm"
                            onClick={() => command('deliver', t('Deliver this order to the customer now?'))}
                        >
                            {t('Deliver now')}
                        </Button>
                    )}
                    {automated && (
                        <Button
                            variant="secondary"
                            size="sm"
                            onClick={() => command('create', t('Create the account on the server now?'))}
                        >
                            {t('Create account')}
                        </Button>
                    )}
                    <Button variant="secondary" size="sm" onClick={() => command('suspend')}>
                        {t('Suspend')}
                    </Button>
                    <Button variant="secondary" size="sm" onClick={() => command('unsuspend')}>
                        {t('Unsuspend')}
                    </Button>
                    <Button variant="secondary" size="sm" onClick={() => command('welcome')}>
                        {t('Resend welcome email')}
                    </Button>
                    <Button
                        variant="danger"
                        size="sm"
                        onClick={() =>
                            command(
                                'terminate',
                                hosting
                                    ? t('Terminate this service? This removes the account from the server.')
                                    : t('Terminate this service? The customer loses access in the client area.'),
                            )
                        }
                    >
                        {t('Terminate')}
                    </Button>
                </div>
            </Card>

            <form onSubmit={submit}>
                <div className="grid gap-6 xl:grid-cols-3">
                    <Card className="xl:col-span-2">
                        <CardHeader title={t('Service details')} />
                        <div className="grid gap-4 p-5 sm:grid-cols-2">
                            <Field label={t('Status')} error={form.errors.status}>
                                <Select
                                    value={form.data.status}
                                    onChange={(e) => form.setData('status', e.target.value)}
                                >
                                    {[
                                        tk('pending'),
                                        tk('active'),
                                        tk('suspended'),
                                        tk('terminated'),
                                        tk('cancelled'),
                                    ].map((status) => (
                                        <option key={status} value={status}>
                                            {t(status)}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                            {hosting ? (
                                <Field label={t('Domain')} error={form.errors.domain}>
                                    <Input
                                        value={form.data.domain}
                                        onChange={(e) => form.setData('domain', e.target.value)}
                                    />
                                </Field>
                            ) : (
                                <Field label={t('Quantity')} error={form.errors.quantity}>
                                    <Input
                                        inputMode="numeric"
                                        value={form.data.quantity}
                                        onChange={(e) => form.setData('quantity', e.target.value)}
                                    />
                                </Field>
                            )}
                            <Field label={t('Billing cycle')} error={form.errors.billing_cycle}>
                                <Select
                                    value={form.data.billing_cycle}
                                    onChange={(e) => form.setData('billing_cycle', e.target.value)}
                                >
                                    {cycles.map((cycle) => (
                                        <option key={cycle} value={cycle}>
                                            {cycleAdjective(cycle)}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                            <Field label={t('Recurring amount')} error={form.errors.recurring_amount}>
                                <Input
                                    inputMode="decimal"
                                    value={form.data.recurring_amount}
                                    onChange={(e) => form.setData('recurring_amount', e.target.value)}
                                />
                            </Field>
                            <Field label={t('Next due date')} error={form.errors.next_due_date}>
                                <Input
                                    type="date"
                                    value={form.data.next_due_date}
                                    onChange={(e) => form.setData('next_due_date', e.target.value)}
                                />
                            </Field>
                            {!hosting && (
                                <Field
                                    label={t('Licence keys')}
                                    hint={
                                        license_key
                                            ? t('Current: :value', { value: license_key.split('\n').join(', ') })
                                            : t('None assigned')
                                    }
                                    className="sm:col-span-2"
                                >
                                    <Textarea
                                        rows={2}
                                        className="font-mono text-xs"
                                        placeholder={t('Leave blank to keep. One per line.')}
                                        value={form.data.license_key}
                                        onChange={(e) => form.setData('license_key', e.target.value)}
                                    />
                                </Field>
                            )}
                            {hosting && (
                                <>
                                    <Field label={t('Server')}>
                                        <Select
                                            value={form.data.server_id}
                                            onChange={(e) => form.setData('server_id', e.target.value)}
                                        >
                                            <option value="">{t('None')}</option>
                                            {servers.map((server) => (
                                                <option key={server.id} value={server.id}>
                                                    {server.name}
                                                </option>
                                            ))}
                                        </Select>
                                    </Field>
                                    <Field label={t('Username')}>
                                        <Input
                                            value={form.data.username}
                                            onChange={(e) => form.setData('username', e.target.value)}
                                        />
                                    </Field>
                                    <Field
                                        label={t('Password')}
                                        hint={password ? t('Current: :value', { value: password }) : t('Not set')}
                                    >
                                        <Input
                                            placeholder={t('Leave blank to keep')}
                                            value={form.data.password}
                                            onChange={(e) => form.setData('password', e.target.value)}
                                        />
                                    </Field>
                                    <Field label={t('Dedicated IP')}>
                                        <Input
                                            value={form.data.dedicated_ip}
                                            onChange={(e) => form.setData('dedicated_ip', e.target.value)}
                                        />
                                    </Field>
                                </>
                            )}
                            <Field
                                label={
                                    hosting
                                        ? t('Access details (visible to client)')
                                        : t('Delivery details (visible to client)')
                                }
                                className="sm:col-span-2"
                            >
                                <Textarea
                                    rows={4}
                                    value={form.data.access_details}
                                    onChange={(e) => form.setData('access_details', e.target.value)}
                                />
                            </Field>
                            <Field label={t('Admin notes')} className="sm:col-span-2">
                                <Textarea
                                    rows={3}
                                    value={form.data.admin_notes}
                                    onChange={(e) => form.setData('admin_notes', e.target.value)}
                                />
                            </Field>
                            {service.cancel_requested_at && (
                                <Checkbox
                                    label={t('Withdraw the cancellation request')}
                                    checked={form.data.clear_cancellation}
                                    onChange={(value) => form.setData('clear_cancellation', value)}
                                />
                            )}
                        </div>
                        <div className="flex justify-end border-t border-slate-100 p-5">
                            <Button type="submit" disabled={form.processing}>
                                {t('Save service')}
                            </Button>
                        </div>
                    </Card>
                    <Card className="self-start">
                        <CardHeader title={t('Invoices')} />
                        <InvoicesTable invoices={invoices} base="/admin" />
                    </Card>
                </div>
            </form>

            <Modal open={activating} onClose={() => setActivating(false)} title={t('Activate service')} wide>
                <ActivationForm
                    serviceKey={service.uuid}
                    servers={servers}
                    serverId={service.server_id}
                    hosting={hosting}
                    onDone={() => setActivating(false)}
                />
            </Modal>
        </AdminLayout>
    );
}

/** Re-mounts the page's forms when the record changes so they never resubmit stale values. */
export default function Show(props: Props) {
    return (
        <ShowPage
            key={`${props.service.status}-${props.service.next_due_date}-${props.service.cancel_requested_at}`}
            {...props}
        />
    );
}
