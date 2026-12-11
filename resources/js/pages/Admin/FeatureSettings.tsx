import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import SettingsTabs from '@/components/SettingsTabs';
import { Button, Card, CardHeader, cx, PageHeader } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';

type Switch = { key: string; name: string; description: string; on: boolean };

export default function FeatureSettings({ switches }: { switches: Switch[] }) {
    const t = useT();
    const form = useForm<Record<string, boolean>>(
        Object.fromEntries(switches.map((feature) => [feature.key, feature.on])),
    );

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put('/admin/settings/features', { preserveScroll: true });
    }

    return (
        <AdminLayout>
            <Head title={t('Features')} />
            <PageHeader title={t('Settings')} />
            <SettingsTabs current="features" />
            <form onSubmit={submit} className="max-w-3xl space-y-6">
                <Card>
                    <CardHeader
                        title={t('Choose features')}
                        description={t(
                            'Turn off what your business doesn’t use. Its pages and links disappear for clients and staff; nothing is deleted, so turning it back on brings everything back.',
                        )}
                    />
                    <ul className="divide-y divide-slate-100">
                        {switches.map((feature) => {
                            const on = form.data[feature.key];
                            return (
                                <li key={feature.key} className="flex items-center justify-between gap-6 px-5 py-4">
                                    <div>
                                        <p className="text-sm font-semibold text-ink-900">{feature.name}</p>
                                        <p className="mt-0.5 text-sm text-ink-500">{feature.description}</p>
                                    </div>
                                    <button
                                        type="button"
                                        role="switch"
                                        aria-checked={on}
                                        aria-label={feature.name}
                                        onClick={() => form.setData(feature.key, !on)}
                                        className={cx(
                                            'relative inline-flex h-6 w-11 shrink-0 items-center rounded-full transition-colors',
                                            on ? 'bg-brand-600' : 'bg-slate-300',
                                        )}
                                    >
                                        <span
                                            className={cx(
                                                'inline-block size-5 rounded-full bg-white shadow transition-transform',
                                                on
                                                    ? 'translate-x-5.5 rtl:-translate-x-5.5'
                                                    : 'translate-x-0.5 rtl:-translate-x-0.5',
                                            )}
                                        />
                                    </button>
                                </li>
                            );
                        })}
                    </ul>
                </Card>
                <div className="flex justify-end">
                    <Button type="submit" disabled={form.processing}>
                        {t('Save')}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}
