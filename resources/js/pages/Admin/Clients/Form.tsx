import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { CountrySelect, StateInput } from '@/components/RegionFields';
import { Button, Card, CardHeader, Checkbox, Field, Input, PageHeader, Select, Textarea } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';

export type ClientProfile = {
    id: number;
    uuid: string;
    name: string;
    email: string;
    role: string;
    status: string;
    company: string | null;
    phone: string | null;
    address1: string | null;
    address2: string | null;
    city: string | null;
    state: string | null;
    postcode: string | null;
    country: string | null;
    credit: number;
    tax_id: string | null;
    tax_id_status: string;
    tax_exempt: boolean;
    admin_notes: string | null;
    created_at: string;
};

export default function Form({ client }: { client: ClientProfile | null }) {
    const t = useT();
    const form = useForm({
        name: client?.name ?? '',
        email: client?.email ?? '',
        password: '',
        role: client?.role ?? 'client',
        status: client?.status ?? 'active',
        company: client?.company ?? '',
        phone: client?.phone ?? '',
        address1: client?.address1 ?? '',
        address2: client?.address2 ?? '',
        city: client?.city ?? '',
        state: client?.state ?? '',
        postcode: client?.postcode ?? '',
        country: client?.country ?? '',
        tax_id: client?.tax_id ?? '',
        tax_exempt: client?.tax_exempt ?? false,
        admin_notes: client?.admin_notes ?? '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, password: data.password || null }));
        if (client) form.put(`/admin/clients/${client.uuid}`);
        else form.post('/admin/clients');
    }

    const text = (key: Exclude<keyof typeof form.data, 'admin_notes' | 'tax_exempt'>, label: string, type = 'text') => (
        <Field label={label} error={form.errors[key]}>
            <Input type={type} value={form.data[key]} onChange={(e) => form.setData(key, e.target.value)} />
        </Field>
    );

    return (
        <AdminLayout>
            <Head title={client ? t('Edit :name', { name: client.name }) : t('Add client')} />
            <Link
                href={client ? `/admin/clients/${client.uuid}` : '/admin/clients'}
                className="text-sm font-medium text-ink-500 hover:text-ink-900"
            >
                {t('← Back')}
            </Link>
            <PageHeader title={client ? t('Edit :name', { name: client.name }) : t('Add client')} />
            <form onSubmit={submit} className="space-y-6">
                <Card>
                    <CardHeader title={t('Account')} />
                    <div className="grid gap-4 p-5 sm:grid-cols-2">
                        {text('name', t('Full name'))}
                        {text('email', t('Email'), 'email')}
                        <Field
                            label={client ? t('New password') : t('Password')}
                            hint={
                                client
                                    ? t('Leave blank to keep the current password.')
                                    : t('Leave blank to generate one; the client can reset it.')
                            }
                            error={form.errors.password}
                        >
                            <Input
                                type="password"
                                autoComplete="new-password"
                                value={form.data.password}
                                onChange={(e) => form.setData('password', e.target.value)}
                            />
                        </Field>
                        <div className="grid grid-cols-2 gap-3">
                            <Field label={t('Role')}>
                                <Select value={form.data.role} onChange={(e) => form.setData('role', e.target.value)}>
                                    <option value="client">{t('Client')}</option>
                                    <option value="admin">{t('Admin')}</option>
                                </Select>
                            </Field>
                            <Field label={t('Status')}>
                                <Select
                                    value={form.data.status}
                                    onChange={(e) => form.setData('status', e.target.value)}
                                >
                                    <option value="active">{t('Active')}</option>
                                    <option value="inactive">{t('Inactive')}</option>
                                    <option value="closed">{t('Closed')}</option>
                                </Select>
                            </Field>
                        </div>
                    </div>
                </Card>
                <Card>
                    <CardHeader title={t('Billing details')} />
                    <div className="grid gap-4 p-5 sm:grid-cols-2">
                        {text('company', t('Company'))}
                        {text('phone', t('Phone'))}
                        {text('address1', t('Address line 1'))}
                        {text('address2', t('Address line 2'))}
                        {text('city', t('City'))}
                        {text('postcode', t('Postcode'))}
                        <Field label={t('Country')} error={form.errors.country}>
                            <CountrySelect
                                value={form.data.country}
                                onChange={(country) => form.setData({ ...form.data, country, state: '' })}
                            />
                        </Field>
                        <Field label={t('State / region')} error={form.errors.state}>
                            <StateInput
                                country={form.data.country}
                                value={form.data.state}
                                onChange={(state) => form.setData('state', state)}
                            />
                        </Field>
                    </div>
                </Card>
                <Card>
                    <CardHeader title={t('Tax')} />
                    <div className="grid gap-4 p-5 sm:grid-cols-2">
                        <Field
                            label={t('Tax number')}
                            error={form.errors.tax_id}
                            hint={
                                client?.tax_id && client.tax_id === form.data.tax_id
                                    ? client.tax_id_status === 'valid'
                                        ? t('Verified with VIES.')
                                        : t('Not verified.')
                                    : t('A VAT number, GSTIN or similar.')
                            }
                        >
                            <Input value={form.data.tax_id} onChange={(e) => form.setData('tax_id', e.target.value)} />
                        </Field>
                        <div className="sm:pt-7">
                            <Checkbox
                                label={t('Tax exempt')}
                                description={t('Never charge this client tax.')}
                                checked={form.data.tax_exempt}
                                onChange={(on) => form.setData('tax_exempt', on)}
                            />
                        </div>
                    </div>
                </Card>
                <Card className="p-5">
                    <Field label={t('Admin notes')} hint={t('Only visible to staff.')}>
                        <Textarea
                            rows={3}
                            value={form.data.admin_notes}
                            onChange={(e) => form.setData('admin_notes', e.target.value)}
                        />
                    </Field>
                </Card>
                <div className="flex justify-end">
                    <Button type="submit" disabled={form.processing}>
                        {client ? t('Save client') : t('Create client')}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}
