import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import ClientSelect from '@/components/ClientSelect';
import { MessageFields } from '@/components/TicketThread';
import { Button, Card, Field, Input, PageHeader, Select } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';
import { type Department, PRIORITIES, type Related } from '@/lib/tickets';
import type { ClientOption } from '@/types';

export default function Create({
    clients,
    client_id,
    related,
    departments,
    max_files,
    max_mb,
}: {
    clients: ClientOption[];
    client_id: number | null;
    related: Related[];
    departments: Department[];
    max_files: number;
    max_mb: number;
}) {
    const t = useT();
    const form = useForm({
        client_id: client_id ? String(client_id) : '',
        department_id: departments[0]?.id ?? 0,
        subject: '',
        priority: 'medium',
        related: '',
        message: '',
        attachments: [] as File[],
    });

    function chooseClient(id: string) {
        form.setData((data) => ({ ...data, client_id: id, related: '' }));
        const client = clients.find((option) => String(option.id) === id);
        router.reload({ only: ['related'], data: { client: client?.uuid ?? null } });
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, client_id: Number(data.client_id), related: data.related || null }));
        form.post('/admin/tickets', { forceFormData: true });
    }

    return (
        <AdminLayout>
            <Head title={t('Open ticket')} />
            <Link href="/admin/tickets" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                {t('← Tickets')}
            </Link>
            <PageHeader
                title={t('Open ticket')}
                description={t('Write to a client. They get your message by email and reply from their account.')}
            />
            <form onSubmit={submit} className="max-w-3xl space-y-6">
                <Card className="space-y-4 p-5">
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label={t('Client')} error={form.errors.client_id}>
                            <ClientSelect clients={clients} value={form.data.client_id} onChange={chooseClient} />
                        </Field>
                        <Field label={t('Department')} error={form.errors.department_id}>
                            <Select
                                value={form.data.department_id}
                                onChange={(e) => form.setData('department_id', Number(e.target.value))}
                            >
                                {departments.map((department) => (
                                    <option key={department.id} value={department.id}>
                                        {department.name}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                    </div>
                    <Field label={t('Subject')} error={form.errors.subject}>
                        <Input value={form.data.subject} onChange={(e) => form.setData('subject', e.target.value)} />
                    </Field>
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label={t('Related to')} error={form.errors.related}>
                            <Select
                                value={form.data.related}
                                disabled={!form.data.client_id}
                                onChange={(e) => form.setData('related', e.target.value)}
                            >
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
                        allowFiles
                        maxFiles={max_files}
                        maxMb={max_mb}
                        rows={8}
                    />
                </Card>
                <div className="flex justify-end">
                    <Button type="submit" disabled={form.processing}>
                        {t('Send to client')}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}
