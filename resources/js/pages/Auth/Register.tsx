import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Field, Input } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';
import { useT } from '@/lib/i18n';

export default function Register() {
    const t = useT();
    const form = useForm({ name: '', email: '', company: '', country: '', password: '', password_confirmation: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/register', { onFinish: () => form.reset('password', 'password_confirmation') });
    }

    return (
        <AuthLayout
            title={t('Create your account')}
            description={t('It takes less than a minute.')}
            footer={
                <>
                    {t('Already a customer?')}{' '}
                    <Link href="/login" className="font-semibold text-brand-600">
                        {t('Log in')}
                    </Link>
                </>
            }
        >
            <Head title={t('Create account')} />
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
                <div className="grid grid-cols-3 gap-3">
                    <Field label={t('Company')} className="col-span-2" error={form.errors.company}>
                        <Input value={form.data.company} onChange={(e) => form.setData('company', e.target.value)} />
                    </Field>
                    <Field label={t('Country')} error={form.errors.country}>
                        <Input
                            maxLength={2}
                            placeholder="US"
                            value={form.data.country}
                            onChange={(e) => form.setData('country', e.target.value)}
                        />
                    </Field>
                </div>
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
                    {t('Create account')}
                </Button>
            </form>
        </AuthLayout>
    );
}
