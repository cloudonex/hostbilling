import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Checkbox, Field, Input } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

/** The client sign-in at /login and the staff sign-in at /admin/login; each only accepts its own accounts. */
export default function Login({ area }: { area: 'client' | 'admin' }) {
    const t = useT();
    const { app, demo } = usePage<SharedProps>().props;
    const staff = area === 'admin';
    const action = staff ? '/admin/login' : '/login';
    const form = useForm({ email: '', password: '', remember: false });
    const demoEmail = demo && (staff ? demo.admin : demo.client);

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(action, { onFinish: () => form.reset('password') });
    }

    return (
        <AuthLayout
            badge={staff ? t('Administration') : undefined}
            title={staff ? t('Staff sign in') : t('Welcome back')}
            description={
                staff
                    ? t('Sign in to manage :name.', { name: app.name })
                    : t('Log in to manage your services, domains and invoices.')
            }
            footer={
                staff ? undefined : (
                    <>
                        {t('New here?')}{' '}
                        <Link href="/register" className="font-semibold text-brand-600">
                            {t('Create an account')}
                        </Link>
                    </>
                )
            }
        >
            <Head title={staff ? t('Staff sign in') : t('Log in')} />
            {demo && demoEmail && (
                <div className="mb-6 rounded-xl bg-slate-50 p-4 ring-1 ring-slate-200">
                    <p className="text-sm font-semibold text-ink-900">{t('Try the demo')}</p>
                    <p className="mt-0.5 text-xs text-ink-500">
                        {t('Sign in with one click, or use :email with the password :password.', {
                            email: demoEmail,
                            password: demo.password,
                        })}
                    </p>
                    <Button
                        type="button"
                        className="mt-3 w-full"
                        disabled={form.processing}
                        onClick={() =>
                            router.post(action, { email: demoEmail, password: demo.password, remember: false })
                        }
                    >
                        {staff ? t('Open the demo admin') : t('Open the demo client area')}
                    </Button>
                    <Link
                        href={staff ? '/login' : '/admin/login'}
                        className="mt-3 block text-center text-xs font-semibold text-brand-600 hover:text-brand-700"
                    >
                        {staff ? t('Try the client area instead') : t('Try the admin instead')}{' '}
                        <span className="inline-block rtl:-scale-x-100">→</span>
                    </Link>
                </div>
            )}
            <form onSubmit={submit} className="space-y-4">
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
                    {staff ? t('Sign in') : t('Log in')}
                </Button>
            </form>
        </AuthLayout>
    );
}
