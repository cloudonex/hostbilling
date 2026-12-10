import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import ClientSelect from '@/components/ClientSelect';
import LineItemsEditor, { type DraftLine, emptyLine, toLineInput } from '@/components/LineItemsEditor';
import MarkdownEditor from '@/components/MarkdownEditor';
import { Button, Card, CardHeader, Checkbox, Field, Input, PageHeader } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';
import type { ClientOption } from '@/types';

export default function Create({ clients, client_id }: { clients: ClientOption[]; client_id: number | null }) {
    const t = useT();
    const due = new Date(Date.now() + 7 * 86_400_000).toISOString().slice(0, 10);
    const form = useForm({
        user_id: client_id ? String(client_id) : '',
        due_date: due,
        items: [emptyLine()] as DraftLine[],
        notes: '',
        send_email: true,
    });
    const errors = form.errors as Record<string, string>;

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            user_id: Number(data.user_id) || null,
            items: toLineInput(data.items),
            notes: data.notes || null,
        }));
        form.post('/admin/invoices');
    }

    return (
        <AdminLayout>
            <Head title={t('New invoice')} />
            <Link href="/admin/invoices" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                {t('← Invoices')}
            </Link>
            <PageHeader title={t('New invoice')} description={t('Tax is added automatically using your settings.')} />
            <form onSubmit={submit} className="space-y-6">
                <Card>
                    <div className="grid gap-4 p-5 sm:grid-cols-3">
                        <Field label={t('Client')} error={errors.user_id} className="sm:col-span-2">
                            <ClientSelect
                                clients={clients}
                                value={form.data.user_id}
                                onChange={(value) => form.setData('user_id', value)}
                            />
                        </Field>
                        <Field label={t('Due date')} error={errors.due_date}>
                            <Input
                                type="date"
                                value={form.data.due_date}
                                onChange={(e) => form.setData('due_date', e.target.value)}
                            />
                        </Field>
                    </div>
                </Card>
                <Card>
                    <CardHeader title={t('Line items')} />
                    <div className="p-5">
                        <LineItemsEditor
                            lines={form.data.items}
                            onChange={(items) => form.setData('items', items)}
                            error={
                                errors.items ?? Object.entries(errors).find(([key]) => key.startsWith('items.'))?.[1]
                            }
                        />
                    </div>
                </Card>
                <Card className="space-y-4 p-5">
                    <Field group label={t('Notes (shown on the invoice)')}>
                        <MarkdownEditor
                            compact
                            value={form.data.notes}
                            onChange={(value) => form.setData('notes', value)}
                        />
                    </Field>
                    <Checkbox
                        label={t('Email the invoice to the client')}
                        checked={form.data.send_email}
                        onChange={(value) => form.setData('send_email', value)}
                    />
                </Card>
                <div className="flex justify-end">
                    <Button type="submit" disabled={form.processing}>
                        {t('Create invoice')}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}
