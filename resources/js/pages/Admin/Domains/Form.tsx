import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import ClientSelect from '@/components/ClientSelect';
import CopyField from '@/components/CopyField';
import {
    Button,
    Card,
    CardHeader,
    Checkbox,
    Field,
    Input,
    PageHeader,
    Select,
    StatusBadge,
    Textarea,
} from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { cycleAdjective, fromCents, toCents } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { ClientOption, Domain } from '@/types';

type Props = {
    domain: Domain | null;
    clients: ClientOption[];
    client_id: number | null;
    epp_code?: string | null;
    cycles: string[];
};

export default function Form({ domain, clients, client_id, epp_code, cycles }: Props) {
    const t = useT();
    const nameservers = [...(domain?.nameservers ?? []), '', '', '', ''].slice(
        0,
        Math.max(4, domain?.nameservers.length ?? 0),
    );
    const form = useForm({
        user_id: client_id ? String(client_id) : '',
        name: domain?.name ?? '',
        kind: domain?.kind ?? 'existing',
        registrar: domain?.registrar ?? 'manual',
        status: domain?.status ?? 'active',
        billing_cycle: domain?.billing_cycle ?? 'annually',
        recurring_amount: fromCents(domain?.recurring_amount ?? 0),
        registration_date: domain?.registration_date ?? '',
        expiry_date: domain?.expiry_date ?? '',
        next_due_date: domain?.next_due_date ?? '',
        auto_renew: domain?.auto_renew ?? true,
        nameservers,
        admin_notes: domain?.admin_notes ?? '',
    });
    const errors = form.errors as Record<string, string>;

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            user_id: Number(data.user_id) || null,
            recurring_amount: toCents(data.recurring_amount),
            registration_date: data.registration_date || null,
            expiry_date: data.expiry_date || null,
            next_due_date: data.next_due_date || null,
            admin_notes: data.admin_notes || null,
        }));
        if (domain) form.put(`/admin/domains/${domain.uuid}`, { preserveScroll: true });
        else form.post('/admin/domains');
    }

    return (
        <AdminLayout>
            <Head title={domain ? domain.name : t('Add domain')} />
            <Link href="/admin/domains" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                {t('← Domains')}
            </Link>
            <PageHeader
                title={
                    domain ? (
                        <span className="flex items-center gap-3">
                            {domain.name} <StatusBadge status={domain.status} />
                        </span>
                    ) : (
                        t('Add domain')
                    )
                }
                description={t(
                    'Track any domain for a client. Set the billing cycle to monthly to charge for it every month.',
                )}
            />
            <form onSubmit={submit} className="grid gap-6 xl:grid-cols-3">
                <div className="space-y-6 xl:col-span-2">
                    <Card>
                        <CardHeader title={t('Domain')} />
                        <div className="grid gap-4 p-5 sm:grid-cols-2">
                            <Field label={t('Client')} error={errors.user_id} className="sm:col-span-2">
                                <ClientSelect
                                    clients={clients}
                                    value={form.data.user_id}
                                    onChange={(value) => form.setData('user_id', value)}
                                />
                            </Field>
                            <Field label={t('Domain name')} error={errors.name}>
                                <Input
                                    placeholder="example.com"
                                    value={form.data.name}
                                    onChange={(e) => form.setData('name', e.target.value)}
                                />
                            </Field>
                            <Field label={t('Type')}>
                                <Select value={form.data.kind} onChange={(e) => form.setData('kind', e.target.value)}>
                                    <option value="register">{t('Registration')}</option>
                                    <option value="transfer">{t('Transfer')}</option>
                                    <option value="existing">{t('Existing / managed elsewhere')}</option>
                                </Select>
                            </Field>
                            <Field
                                label={t('Registrar')}
                                error={errors.registrar}
                                hint={t('e.g. manual, namecheap, resellerclub')}
                            >
                                <Input
                                    value={form.data.registrar}
                                    onChange={(e) => form.setData('registrar', e.target.value)}
                                />
                            </Field>
                            <Field label={t('Status')}>
                                <Select
                                    value={form.data.status}
                                    onChange={(e) => form.setData('status', e.target.value)}
                                >
                                    {[
                                        { value: 'pending', label: t('pending') },
                                        { value: 'active', label: t('active') },
                                        { value: 'expired', label: t('expired') },
                                        { value: 'cancelled', label: t('cancelled') },
                                        { value: 'transferred_away', label: t('transferred away') },
                                    ].map((status) => (
                                        <option key={status.value} value={status.value}>
                                            {status.label}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                            <Field label={t('Registration date')}>
                                <Input
                                    type="date"
                                    value={form.data.registration_date}
                                    onChange={(e) => form.setData('registration_date', e.target.value)}
                                />
                            </Field>
                            <Field label={t('Expiry date')}>
                                <Input
                                    type="date"
                                    value={form.data.expiry_date}
                                    onChange={(e) => form.setData('expiry_date', e.target.value)}
                                />
                            </Field>
                        </div>
                    </Card>
                    <Card>
                        <CardHeader title={t('Nameservers')} />
                        <div className="grid gap-3 p-5 sm:grid-cols-2">
                            {form.data.nameservers.map((ns, index) => (
                                <Input
                                    key={index}
                                    placeholder={`ns${index + 1}.example.com`}
                                    value={ns}
                                    onChange={(e) =>
                                        form.setData(
                                            'nameservers',
                                            form.data.nameservers.map((value, i) =>
                                                i === index ? e.target.value : value,
                                            ),
                                        )
                                    }
                                />
                            ))}
                        </div>
                    </Card>
                </div>
                <div className="space-y-6">
                    <Card>
                        <CardHeader title={t('Billing')} />
                        <div className="space-y-4 p-5">
                            <Field label={t('Billing cycle')} error={errors.billing_cycle}>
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
                            <Field label={t('Recurring amount')} error={errors.recurring_amount}>
                                <Input
                                    inputMode="decimal"
                                    value={form.data.recurring_amount}
                                    onChange={(e) => form.setData('recurring_amount', e.target.value)}
                                />
                            </Field>
                            <Field label={t('Next due date')} hint={t('Leave blank for no invoices.')}>
                                <Input
                                    type="date"
                                    value={form.data.next_due_date}
                                    onChange={(e) => form.setData('next_due_date', e.target.value)}
                                />
                            </Field>
                            <Checkbox
                                label={t('Auto-renew')}
                                description={t('Create renewal invoices automatically')}
                                checked={form.data.auto_renew}
                                onChange={(value) => form.setData('auto_renew', value)}
                            />
                        </div>
                    </Card>
                    {epp_code && (
                        <Card className="p-5">
                            <CopyField label={t('EPP code')} value={epp_code} secret />
                        </Card>
                    )}
                    <Card className="p-5">
                        <Field label={t('Admin notes')}>
                            <Textarea
                                rows={3}
                                value={form.data.admin_notes}
                                onChange={(e) => form.setData('admin_notes', e.target.value)}
                            />
                        </Field>
                    </Card>
                    <Button type="submit" className="w-full" disabled={form.processing}>
                        {domain ? t('Save domain') : t('Add domain')}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}
