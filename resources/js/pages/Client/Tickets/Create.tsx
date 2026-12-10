import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { MessageFields } from '@/components/TicketThread';
import { Button, Card, cx, Field, Input, PageHeader, Select } from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { articleUrl, useHelpSuggestions } from '@/lib/help';
import { useT } from '@/lib/i18n';
import { type Department, PRIORITIES, type Related } from '@/lib/tickets';

export default function Create({
    departments,
    related,
    attachments,
    max_files,
    max_mb,
}: {
    departments: Department[];
    related: Related[];
    attachments: boolean;
    max_files: number;
    max_mb: number;
}) {
    const t = useT();
    const form = useForm({
        department_id: departments[0]?.id ?? 0,
        subject: '',
        priority: 'medium',
        related: '',
        message: '',
        attachments: [] as File[],
    });

    const { results: suggestions } = useHelpSuggestions(form.data.subject);

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, related: data.related || null }));
        form.post('/client/tickets', { forceFormData: true });
    }

    return (
        <ClientLayout>
            <Head title={t('Open ticket')} />
            <Link href="/client/tickets" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                {t('← Support tickets')}
            </Link>
            <PageHeader title={t('Open ticket')} description={t('Tell us what you need and we’ll get back to you.')} />
            <form onSubmit={submit} className="max-w-3xl space-y-6">
                <Card className="space-y-5 p-5">
                    <fieldset>
                        <legend className="mb-2 text-sm font-medium text-ink-700">{t('Department')}</legend>
                        <div className="grid gap-3 sm:grid-cols-3">
                            {departments.map((department) => (
                                <label
                                    key={department.id}
                                    className={cx(
                                        'cursor-pointer rounded-xl border p-4 text-sm transition',
                                        form.data.department_id === department.id
                                            ? 'border-brand-500 bg-brand-50 ring-2 ring-brand-500/20'
                                            : 'border-slate-200 hover:border-slate-300',
                                    )}
                                >
                                    <input
                                        type="radio"
                                        name="department"
                                        className="sr-only"
                                        checked={form.data.department_id === department.id}
                                        onChange={() => form.setData('department_id', department.id)}
                                    />
                                    <span className="block font-semibold">{department.name}</span>
                                    {department.description && (
                                        <span className="mt-1 block text-xs text-ink-500">
                                            {department.description}
                                        </span>
                                    )}
                                </label>
                            ))}
                        </div>
                        {form.errors.department_id && (
                            <p className="mt-1 text-xs font-medium text-rose-600">
                                {t.message(form.errors.department_id)}
                            </p>
                        )}
                    </fieldset>
                    <Field label={t('Subject')} error={form.errors.subject}>
                        <Input value={form.data.subject} onChange={(e) => form.setData('subject', e.target.value)} />
                    </Field>
                    {suggestions.length > 0 && (
                        <div className="rounded-xl border border-brand-100 bg-brand-50/60 p-4" aria-live="polite">
                            <p className="text-sm font-semibold text-brand-900">
                                {t('These articles might answer your question')}
                            </p>
                            <ul className="mt-2 space-y-1.5">
                                {suggestions.slice(0, 4).map((article) => (
                                    <li key={article.slug}>
                                        <a
                                            href={articleUrl(article.slug)}
                                            target="_blank"
                                            rel="noreferrer"
                                            className="text-sm font-medium text-brand-700 hover:underline"
                                        >
                                            {article.title}
                                        </a>
                                        <span className="ms-2 text-xs text-ink-500">{article.category}</span>
                                    </li>
                                ))}
                            </ul>
                        </div>
                    )}
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label={t('Related to')} error={form.errors.related}>
                            <Select value={form.data.related} onChange={(e) => form.setData('related', e.target.value)}>
                                <option value="">{t('Nothing in particular')}</option>
                                {related.map((item) => (
                                    <option key={item.uuid} value={item.uuid}>
                                        {item.label}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Field label={t('Priority')} error={form.errors.priority}>
                            <Select
                                value={form.data.priority}
                                onChange={(e) => form.setData('priority', e.target.value)}
                            >
                                {Object.entries(PRIORITIES).map(([value, label]) => (
                                    <option key={value} value={value}>
                                        {t(label)}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                    </div>
                    <MessageFields
                        message={form.data.message}
                        onMessage={(message) => form.setData('message', message)}
                        files={form.data.attachments}
                        onFiles={(files) => form.setData('attachments', files)}
                        errors={form.errors}
                        allowFiles={attachments}
                        maxFiles={max_files}
                        maxMb={max_mb}
                        rows={8}
                    />
                </Card>
                <div className="flex justify-end">
                    <Button type="submit" disabled={form.processing}>
                        {t('Open ticket')}
                    </Button>
                </div>
            </form>
        </ClientLayout>
    );
}
