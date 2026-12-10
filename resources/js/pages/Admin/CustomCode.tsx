import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import SettingsTabs from '@/components/SettingsTabs';
import { Button, Card, CardHeader, Field, PageHeader, Textarea } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';

type Code = { website_head: string; website_body: string; portal_head: string; portal_body: string };

export default function CustomCode({ code }: { code: Code }) {
    const t = useT();
    const form = useForm<Code>(code);

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put('/admin/settings/custom-code', { preserveScroll: true });
    }

    const area = (prefix: 'website' | 'portal', title: string, description: string) => (
        <Card>
            <CardHeader title={title} description={description} />
            <div className="space-y-5 p-5">
                {(
                    [
                        [
                            `${prefix}_head`,
                            t('Inside <head>'),
                            t('For analytics and tracking tags, such as Google Analytics or Tag Manager.'),
                        ],
                        [
                            `${prefix}_body`,
                            t('Before </body>'),
                            t('For widgets that load after the page, such as live chat.'),
                        ],
                    ] as const
                ).map(([key, label, hint]) => (
                    <Field key={key} label={label} hint={hint} error={form.errors[key]}>
                        <Textarea
                            value={form.data[key]}
                            onChange={(event) => form.setData(key, event.target.value)}
                            rows={7}
                            spellCheck={false}
                            dir="ltr"
                            placeholder={'<script>…</script>'}
                            className="font-mono text-xs leading-relaxed"
                        />
                    </Field>
                ))}
            </div>
        </Card>
    );

    return (
        <AdminLayout>
            <Head title={t('Custom code')} />
            <PageHeader title={t('Settings')} />
            <SettingsTabs current="code" />
            <form onSubmit={submit} className="max-w-4xl space-y-6">
                <div className="rounded-xl bg-amber-50 p-4 text-sm text-amber-900 ring-1 ring-amber-200">
                    <p className="font-semibold">{t('Code here runs in your visitors’ and clients’ browsers.')}</p>
                    <p className="mt-1">
                        {t(
                            'Paste only code from services you trust, exactly as they give it to you. It is never added to the admin area.',
                        )}
                    </p>
                </div>
                {area(
                    'website',
                    t('Website'),
                    t('Your storefront, pages, domain search, cart, announcements and help centre.'),
                )}
                {area(
                    'portal',
                    t('Client portal'),
                    t('The client area and its sign-in, sign-up and account setup pages.'),
                )}
                <div className="flex justify-end">
                    <Button type="submit" disabled={form.processing}>
                        {t('Save')}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}
