import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Checkbox, Field, Input } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

export default function Login() {
    const t = useT();
    const { demo } = usePage<SharedProps>().props;
    const form = useForm({ email: '', password: '', remember: false });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/login', { onFinish: () => form.reset('password') });
    }

    return (
        <AuthLayout
            title={t('Welcome back')}
            description={t('Log in to manage your services, domains and invoices.')}
            footer={
                <>
                    {t('New here?')}{' '}
                    <Link href="/register" className="font-semibold text-brand-600">
                        {t('Create an account')}
                    </Link>
                </>
            }
        >
            <Head title={t('Log in')} />
            {demo && (
                <div className="mb-6 rounded-xl bg-brand-50 p-4 ring-1 ring-brand-100">
                    <p className="text-sm font-semibold text-ink-900">{t('Try the demo')}</p>
                    <p className="mt-0.5 text-xs text-ink-500">
                        {t('Sign in with one click. The password for both is :password.', { password: demo.password })}
                    </p>
                    <div className="mt-3 grid grid-cols-2 gap-2">
                        {(
                            [
                                [t('Admin area'), demo.admin],
                                [t('Client area'), demo.client],
                            ] as const
                        ).map(([label, email]) => (
                            <Button
                                key={email}
                                type="button"
                                variant="secondary"
                                disabled={form.processing}
                                onClick={() =>
                                    router.post('/login', { email, password: demo.password, remember: false })
                                }
                            >
                                {label}
                            </Button>
                        ))}
                    </div>
                </div>
            )}
            <form onSubmit={submit} className="space-y-5">
                <Field label={t('Email')} error={form.errors.email}>
                    <Input
                        type="email"
                        autoComplete="email"
                        autoFocus
                        value={form.data.email}
                        onChange={(e) => form.setData('email', e.target.value)}
                    />
                </Field>
                <Field label={t('Password')} error={form.errors.password}>
                    <Input
                        type="password"
                        autoComplete="current-password"
                        value={form.data.password}
                        onChange={(e) => form.setData('password', e.target.value)}
                    />
                </Field>
                <Checkbox
                    label={t('Keep me signed in')}
                    checked={form.data.remember}
                    onChange={(value) => form.setData('remember', value)}
                />
                <Button type="submit" size="lg" className="w-full" disabled={form.processing}>
                    {t('Log in')}
                </Button>
            </form>
        </AuthLayout>
    );
}
