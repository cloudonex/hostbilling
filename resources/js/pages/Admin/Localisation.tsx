import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import SettingsTabs from '@/components/SettingsTabs';
import { Button, Card, CardHeader, Checkbox, cx, Field, PageHeader, Select } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';

type Language = { code: string; name: string; coverage: number };

type Props = {
    localisation: {
        default_locale: string;
        admin_locale: string;
        locales: string[];
        language_switcher: boolean;
        detect_browser_language: boolean;
    };
    languages: Language[];
};

export default function Localisation({ localisation, languages }: Props) {
    const t = useT();
    const form = useForm(localisation);
    const { data } = form;

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put('/admin/settings/localisation', { preserveScroll: true, preserveState: false });
    }

    function toggle(code: string, on: boolean) {
        form.setData(
            'locales',
            on ? [...data.locales, code] : data.locales.filter((item) => item !== code || item === data.default_locale),
        );
    }

    const options = languages.map((language) => (
        <option key={language.code} value={language.code}>
            {language.name}
        </option>
    ));

    return (
        <AdminLayout>
            <Head title={t('Languages')} />
            <PageHeader title={t('Settings')} />
            <SettingsTabs current="languages" />
            <p className="mb-6 text-sm text-ink-500">
                {t('Choose the language of your website, client area and emails, and whether visitors can switch.')}
            </p>
            <form onSubmit={submit} className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_22rem]">
                <div className="space-y-6">
                    <Card>
                        <CardHeader title={t('System language')} />
                        <div className="grid gap-5 p-5 sm:grid-cols-2">
                            <Field
                                label={t('Website & client area')}
                                error={form.errors.default_locale}
                                hint={t('Visitors and clients see this unless they choose another language.')}
                            >
                                <Select
                                    value={data.default_locale}
                                    onChange={(e) =>
                                        form.setData({
                                            ...data,
                                            default_locale: e.target.value,
                                            locales: data.locales.includes(e.target.value)
                                                ? data.locales
                                                : [...data.locales, e.target.value],
                                        })
                                    }
                                >
                                    {options}
                                </Select>
                            </Field>
                            <Field
                                label={t('Admin panel')}
                                error={form.errors.admin_locale}
                                hint={t('For staff who haven’t picked their own language.')}
                            >
                                <Select
                                    value={data.admin_locale}
                                    onChange={(e) => form.setData('admin_locale', e.target.value)}
                                >
                                    {options}
                                </Select>
                            </Field>
                        </div>
                    </Card>

                    <Card>
                        <CardHeader
                            title={t('Website languages')}
                            description={t('How visitors and clients get their language.')}
                        />
                        <div className="grid gap-3 p-5 sm:grid-cols-2">
                            {[
                                {
                                    value: false,
                                    title: t('One global language'),
                                    text: t(
                                        'Everyone sees the website, client area and emails in the default language.',
                                    ),
                                },
                                {
                                    value: true,
                                    title: t('Language switcher'),
                                    text: t(
                                        'Visitors pick from the languages below. Clients can also set one in their profile.',
                                    ),
                                },
                            ].map((mode) => (
                                <button
                                    key={String(mode.value)}
                                    type="button"
                                    onClick={() => form.setData('language_switcher', mode.value)}
                                    className={cx(
                                        'rounded-xl border p-4 text-start transition',
                                        data.language_switcher === mode.value
                                            ? 'border-brand-500 bg-brand-50/60 ring-2 ring-brand-500/20'
                                            : 'border-slate-200 hover:border-slate-300',
                                    )}
                                >
                                    <p className="text-sm font-semibold">{mode.title}</p>
                                    <p className="mt-1 text-xs text-ink-500">{mode.text}</p>
                                </button>
                            ))}
                        </div>
                        {data.language_switcher && (
                            <div className="space-y-4 border-t border-slate-100 p-5">
                                <p className="text-sm font-medium text-ink-700">{t('Offered languages')}</p>
                                <div className="grid gap-3 sm:grid-cols-2">
                                    {languages.map((language) => (
                                        <Checkbox
                                            key={language.code}
                                            label={
                                                language.code === data.default_locale
                                                    ? `${language.name} · ${t('default')}`
                                                    : language.name
                                            }
                                            checked={
                                                data.locales.includes(language.code) ||
                                                language.code === data.default_locale
                                            }
                                            onChange={(on) => toggle(language.code, on)}
                                        />
                                    ))}
                                </div>
                                <Checkbox
                                    label={t('Match the visitor’s browser language')}
                                    description={t(
                                        'First-time visitors get their browser’s language when you offer it, until they pick one.',
                                    )}
                                    checked={data.detect_browser_language}
                                    onChange={(on) => form.setData('detect_browser_language', on)}
                                />
                            </div>
                        )}
                    </Card>
                    <div className="flex justify-end">
                        <Button type="submit" disabled={form.processing}>
                            {t('Save language settings')}
                        </Button>
                    </div>
                </div>

                <Card className="self-start">
                    <CardHeader title={t('Installed languages')} />
                    <ul className="divide-y divide-slate-100">
                        {languages.map((language) => (
                            <li key={language.code} className="px-5 py-3">
                                <div className="flex items-center justify-between text-sm">
                                    <span className="font-medium">{language.name}</span>
                                    <span className="text-xs text-ink-500">
                                        {t(':percent% translated', { percent: language.coverage })}
                                    </span>
                                </div>
                                <div className="mt-2 h-1.5 overflow-hidden rounded-full bg-slate-100">
                                    <div
                                        className="h-full rounded-full bg-brand-500"
                                        style={{ width: `${language.coverage}%` }}
                                    />
                                </div>
                            </li>
                        ))}
                    </ul>
                    <p className="border-t border-slate-100 px-5 py-3 text-xs text-ink-500">
                        {t('Staff can choose their own language from the menu at the top of the admin panel.')}
                    </p>
                </Card>
            </form>
        </AdminLayout>
    );
}
