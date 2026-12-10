import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Field, Input } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';
import { useT } from '@/lib/i18n';

export default function Setup({ token }: { token: string }) {
    const t = useT();
    const form = useForm({ name: '', email: '', password: '', password_confirmation: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`/setup/${encodeURIComponent(token)}`, {
            onFinish: () => form.reset('password', 'password_confirmation'),
        });
    }

    return (
        <AuthLayout
            title={t('Welcome to HostBilling')}
            description={t('Create the administrator account. This page closes once it exists.')}
        >
            <Head title={t('Set up')} />
            <form onSubmit={submit} className="space-y-4">
                <Field label={t('Full name')} error={form.errors.name}>
                    <Input
                        autoComplete="name"
                        value={form.data.name}
                        onChange={(e) => form.setData('name', e.target.value)}
                    />
                </Field>
                <Field label={t('Email')} error={form.errors.email}>
                    <Input
                        type="email"
                        autoComplete="email"
                        value={form.data.email}
                        onChange={(e) => form.setData('email', e.target.value)}
                    />
                </Field>
                <Field label={t('Password')} error={form.errors.password}>
                    <Input
                        type="password"
                        autoComplete="new-password"
                        value={form.data.password}
                        onChange={(e) => form.setData('password', e.target.value)}
                    />
                </Field>
                <Field label={t('Confirm password')}>
                    <Input
                        type="password"
                        autoComplete="new-password"
                        value={form.data.password_confirmation}
                        onChange={(e) => form.setData('password_confirmation', e.target.value)}
                    />
                </Field>
                <Button type="submit" size="lg" className="w-full" disabled={form.processing}>
                    {t('Create administrator')}
                </Button>
            </form>
        </AuthLayout>
    );
}
