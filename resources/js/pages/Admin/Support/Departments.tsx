import { Head, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import SupportTabs from '@/components/SupportTabs';
import {
    Button,
    Card,
    CardHeader,
    Checkbox,
    Empty,
    Field,
    Input,
    Modal,
    PageHeader,
    Table,
    Td,
    Th,
} from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';

type DepartmentRow = {
    uuid: string;
    name: string;
    description: string | null;
    email: string | null;
    visible: boolean;
    sort: number;
    tickets: number;
};

type Support = { auto_close_days: number; client_attachments: boolean };

export default function Departments({ departments, support }: { departments: DepartmentRow[]; support: Support }) {
    const t = useT();
    const [editing, setEditing] = useState<DepartmentRow | 'new' | null>(null);

    return (
        <AdminLayout>
            <Head title={t('Departments')} />
            <PageHeader
                title={t('Departments & replies')}
                description={t('Where tickets go, and the answers your team uses most.')}
                actions={<Button onClick={() => setEditing('new')}>{t('Add department')}</Button>}
            />
            <SupportTabs current="departments" />
            <div className="grid gap-6 xl:grid-cols-3">
                <Card className="xl:col-span-2">
                    {departments.length === 0 ? (
                        <Empty title={t('No departments yet')} />
                    ) : (
                        <Table>
                            <thead>
                                <tr>
                                    <Th>{t('Department')}</Th>
                                    <Th>{t('Notifications')}</Th>
                                    <Th>{t('Tickets')}</Th>
                                    <Th />
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100">
                                {departments.map((department) => (
                                    <tr key={department.uuid}>
                                        <Td>
                                            <p className="font-semibold">
                                                {department.name}
                                                {!department.visible && (
                                                    <span className="ms-2 rounded-full bg-slate-100 px-2 py-0.5 text-xs font-medium text-ink-500">
                                                        {t('Staff only')}
                                                    </span>
                                                )}
                                            </p>
                                            {department.description && (
                                                <p className="text-xs text-ink-500">{department.description}</p>
                                            )}
                                        </Td>
                                        <Td className="text-ink-500">{department.email ?? t('Company email')}</Td>
                                        <Td>{department.tickets}</Td>
                                        <Td className="text-end">
                                            <button
                                                type="button"
                                                className="text-sm font-semibold text-brand-600 hover:text-brand-800"
                                                onClick={() => setEditing(department)}
                                            >
                                                {t('Edit')}
                                            </button>
                                        </Td>
                                    </tr>
                                ))}
                            </tbody>
                        </Table>
                    )}
                </Card>
                <SettingsCard support={support} />
            </div>
            {editing && (
                <DepartmentModal department={editing === 'new' ? null : editing} onClose={() => setEditing(null)} />
            )}
        </AdminLayout>
    );
}

function DepartmentModal({ department, onClose }: { department: DepartmentRow | null; onClose: () => void }) {
    const t = useT();
    const form = useForm({
        name: department?.name ?? '',
        description: department?.description ?? '',
        email: department?.email ?? '',
        visible: department?.visible ?? true,
        sort: department?.sort ?? 0,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        const options = { preserveScroll: true, onSuccess: onClose };
        if (department) form.put(`/admin/ticket-departments/${department.uuid}`, options);
        else form.post('/admin/ticket-departments', options);
    }

    return (
        <Modal open onClose={onClose} title={department ? department.name : t('Add department')}>
            <form onSubmit={submit} className="space-y-4">
                <Field label={t('Name')} error={form.errors.name}>
                    <Input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} />
                </Field>
                <Field
                    label={t('Description')}
                    error={form.errors.description}
                    hint={t('Shown to clients when they choose.')}
                >
                    <Input
                        value={form.data.description}
                        onChange={(e) => form.setData('description', e.target.value)}
                    />
                </Field>
                <Field
                    label={t('Notification email')}
                    error={form.errors.email}
                    hint={t(
                        'New tickets and client replies go here until someone is assigned. Blank uses the company email.',
                    )}
                >
                    <Input
                        type="email"
                        value={form.data.email}
                        onChange={(e) => form.setData('email', e.target.value)}
                    />
                </Field>
                <div className="grid grid-cols-2 gap-4">
                    <Field label={t('Order')} error={form.errors.sort}>
                        <Input
                            type="number"
                            value={form.data.sort}
                            onChange={(e) => form.setData('sort', Number(e.target.value))}
                        />
                    </Field>
                    <div className="pt-7">
                        <Checkbox
                            label={t('Clients can choose it')}
                            checked={form.data.visible}
                            onChange={(visible) => form.setData('visible', visible)}
                        />
                    </div>
                </div>
                <div className="flex items-center justify-between pt-2">
                    {department ? (
                        <Button
                            type="button"
                            variant="ghost"
                            className="text-rose-600"
                            onClick={() =>
                                confirm(t('Delete this department?')) &&
                                router.delete(`/admin/ticket-departments/${department.uuid}`, { onSuccess: onClose })
                            }
                        >
                            {t('Delete')}
                        </Button>
                    ) : (
                        <span />
                    )}
                    <Button type="submit" disabled={form.processing}>
                        {department ? t('Save') : t('Add department')}
                    </Button>
                </div>
            </form>
        </Modal>
    );
}

function SettingsCard({ support }: { support: Support }) {
    const t = useT();
    const form = useForm(support);

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put('/admin/support-settings', { preserveScroll: true });
    }

    return (
        <Card>
            <CardHeader title={t('Support settings')} />
            <form onSubmit={submit} className="space-y-4 p-5">
                <Field
                    label={t('Close answered tickets after')}
                    error={form.errors.auto_close_days}
                    hint={t('Days without a reply from the client. 0 never closes them.')}
                >
                    <Input
                        type="number"
                        min={0}
                        max={365}
                        value={form.data.auto_close_days}
                        onChange={(e) => form.setData('auto_close_days', Number(e.target.value))}
                    />
                </Field>
                <Checkbox
                    label={t('Clients can attach files')}
                    description={t('Images, PDFs, text files, spreadsheets, Word documents and ZIP files.')}
                    checked={form.data.client_attachments}
                    onChange={(on) => form.setData('client_attachments', on)}
                />
                <div className="flex justify-end">
                    <Button type="submit" size="sm" disabled={form.processing || !form.isDirty}>
                        {t('Save')}
                    </Button>
                </div>
            </form>
        </Card>
    );
}
