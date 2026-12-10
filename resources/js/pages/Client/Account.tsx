import { Head, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { useLanguageChoices } from '@/components/LanguageSwitcher';
import { Button, Card, CardHeader, Field, Input, PageHeader, Select } from '@/components/ui';
import { CountrySelect, StateInput } from '@/components/RegionFields';
import ClientLayout from '@/layouts/ClientLayout';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

type Profile = {
    name: string;
    email: string;
    company: string | null;
    phone: string | null;
    address1: string | null;
    address2: string | null;
    city: string | null;
    state: string | null;
    postcode: string | null;
    country: string | null;
    locale: string | null;
    tax_id: string | null;
    tax_id_status: string;
};

export default function Account({ profile }: { profile: Profile }) {
    const t = useT();
    const { locale } = usePage<SharedProps>().props;
    const languages = useLanguageChoices();
    const defaultName = languages.find((language) => language.code === locale.default)?.name ?? locale.default;
    const details = useForm({
        name: profile.name,
        company: profile.company ?? '',
        phone: profile.phone ?? '',
        address1: profile.address1 ?? '',
        address2: profile.address2 ?? '',
        city: profile.city ?? '',
        state: profile.state ?? '',
        postcode: profile.postcode ?? '',
        country: profile.country ?? '',
        tax_id: profile.tax_id ?? '',
        locale: profile.locale ?? '',
    });
    const password = useForm({ current_password: '', password: '', password_confirmation: '' });

    function saveDetails(event: FormEvent) {
        event.preventDefault();
        details.put('/client/account', { preserveScroll: true });
    }

    function savePassword(event: FormEvent) {
        event.preventDefault();
        password.put('/client/account/password', { preserveScroll: true, onSuccess: () => password.reset() });
    }

    const text = (key: keyof typeof details.data, label: string, className?: string) => (
        <Field label={label} error={details.errors[key]} className={className}>
            <Input value={details.data[key]} onChange={(e) => details.setData(key, e.target.value)} />
        </Field>
    );

    return (
        <ClientLayout>
            <Head title={t('Profile & security')} />
            <PageHeader title={t('Profile & security')} description={profile.email} />
            <div className="grid gap-6 lg:grid-cols-3">
                <form onSubmit={saveDetails} className="lg:col-span-2">
                    <Card>
                        <CardHeader title={t('Billing details')} description={t('Shown on your invoices.')} />
                        <div className="grid gap-4 p-5 sm:grid-cols-2">
                            {text('name', t('Full name'))}
                            {text('company', t('Company'))}
                            {text('phone', t('Phone'))}
                            {text('address1', t('Address line 1'))}
                            {text('address2', t('Address line 2'))}
                            {text('city', t('City'))}
                            {text('postcode', t('Postcode'))}
                            <Field label={t('Country')} error={details.errors.country}>
                                <CountrySelect
                                    value={details.data.country}
                                    onChange={(country) => details.setData({ ...details.data, country, state: '' })}
                                />
                            </Field>
                            <Field label={t('State / region')} error={details.errors.state}>
                                <StateInput
                                    country={details.data.country}
                                    value={details.data.state}
                                    onChange={(state) => details.setData('state', state)}
                                />
                            </Field>
                            <Field
                                label={t('Tax number')}
                                error={details.errors.tax_id}
                                hint={
                                    profile.tax_id_status === 'valid'
                                        ? t('Verified. Shown on your invoices.')
                                        : t(
                                              'For businesses: your VAT number, GSTIN or similar, shown on your invoices.',
                                          )
                                }
                            >
                                <Input
                                    value={details.data.tax_id}
                                    onChange={(e) => details.setData('tax_id', e.target.value)}
                                />
                            </Field>
                            {languages.length > 1 && (
                                <Field
                                    label={t('Language')}
                                    error={details.errors.locale}
                                    hint={t('Used for this site and the emails we send you.')}
                                >
                                    <Select
                                        value={details.data.locale}
                                        onChange={(e) => details.setData('locale', e.target.value)}
                                    >
                                        <option value="">{t('Default (:language)', { language: defaultName })}</option>
                                        {languages.map((language) => (
                                            <option key={language.code} value={language.code}>
                                                {language.name}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                            )}
                        </div>
                        <div className="flex justify-end border-t border-slate-100 p-5">
                            <Button type="submit" disabled={details.processing}>
                                {t('Save details')}
                            </Button>
                        </div>
                    </Card>
                </form>
                <form onSubmit={savePassword}>
                    <Card>
                        <CardHeader title={t('Change password')} />
                        <div className="space-y-4 p-5">
                            <Field label={t('Current password')} error={password.errors.current_password}>
                                <Input
                                    type="password"
                                    autoComplete="current-password"
                                    value={password.data.current_password}
                                    onChange={(e) => password.setData('current_password', e.target.value)}
                                />
                            </Field>
                            <Field label={t('New password')} error={password.errors.password}>
                                <Input
                                    type="password"
                                    autoComplete="new-password"
                                    value={password.data.password}
                                    onChange={(e) => password.setData('password', e.target.value)}
                                />
                            </Field>
                            <Field label={t('Confirm new password')}>
                                <Input
                                    type="password"
                                    autoComplete="new-password"
                                    value={password.data.password_confirmation}
                                    onChange={(e) => password.setData('password_confirmation', e.target.value)}
                                />
                            </Field>
                            <Button type="submit" className="w-full" disabled={password.processing}>
                                {t('Update password')}
                            </Button>
                        </div>
                    </Card>
                </form>
            </div>
        </ClientLayout>
    );
}
