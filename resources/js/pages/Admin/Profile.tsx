import { Head, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Card, CardHeader, Field, Input, PageHeader, Select } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

type Profile = { name: string; email: string; locale: string | null };

export default function Profile({ profile }: { profile: Profile }) {
    const t = useT();
    const { locale } = usePage<SharedProps>().props;
    const defaultName = locale.all.find((language) => language.code === locale.default)?.name ?? locale.default;
    const details = useForm({ name: profile.name, locale: profile.locale ?? '' });
    const password = useForm({ current_password: '', password: '', password_confirmation: '' });

    function saveDetails(event: FormEvent) {
        event.preventDefault();
        details.put('/admin/profile', { preserveScroll: true });
    }

    function savePassword(event: FormEvent) {
        event.preventDefault();
        password.put('/admin/profile/password', { preserveScroll: true, onSuccess: () => password.reset() });
    }

    return (
        <AdminLayout>
            <Head title={t('My profile')} />
            <PageHeader title={t('My profile')} description={t('Your name, language and password.')} />
            <div className="grid max-w-5xl gap-6 lg:grid-cols-2">
                <form onSubmit={saveDetails}>
                    <Card>
                        <CardHeader title={t('Your details')} />
                        <div className="space-y-4 p-5">
                            <Field label={t('Name')} error={details.errors.name}>
                                <Input
                                    value={details.data.name}
                                    onChange={(e) => details.setData('name', e.target.value)}
                                    autoComplete="name"
                                />
                            </Field>
                            <Field label={t('Email')} hint={t('An administrator can change it under Staff & roles.')}>
                                <Input value={profile.email} disabled />
                            </Field>
                            {locale.all.length > 1 && (
                                <Field
                                    label={t('Language')}
                                    error={details.errors.locale}
                                    hint={t('Used for the admin and the emails sent to you.')}
                                >
                                    <Select
                                        value={details.data.locale}
                                        onChange={(e) => details.setData('locale', e.target.value)}
                                    >
                                        <option value="">{t('Default (:language)', { language: defaultName })}</option>
                                        {locale.all.map((language) => (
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
        </AdminLayout>
    );
}
