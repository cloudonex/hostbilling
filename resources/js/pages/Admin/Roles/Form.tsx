import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Card, CardHeader, Checkbox, Field, Input, PageHeader } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';
import type { PermissionGroup } from '@/pages/Admin/Roles/Index';

type Role = { uuid: string; name: string; description: string | null; permissions: string[]; members: number };

export default function Form({ role, groups }: { role: Role | null; groups: PermissionGroup[] }) {
    const t = useT();
    const form = useForm({
        name: role?.name ?? '',
        description: role?.description ?? '',
        permissions: role?.permissions ?? ([] as string[]),
    });
    const granted = new Set(form.data.permissions);

    function toggle(keys: string[], on: boolean) {
        const next = new Set(granted);
        for (const key of keys) {
            if (on) next.add(key);
            else next.delete(key);
        }
        form.setData('permissions', [...next]);
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        if (role) form.put(`/admin/roles/${role.uuid}`);
        else form.post('/admin/roles');
    }

    return (
        <AdminLayout>
            <Head title={role ? role.name : t('Add role')} />
            <Link href="/admin/roles" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                {t('← Roles')}
            </Link>
            <PageHeader
                title={role ? role.name : t('Add role')}
                actions={
                    role && (
                        <Button
                            variant="ghost"
                            disabled={role.members > 0}
                            title={role.members > 0 ? t('Give its staff another role before deleting it.') : undefined}
                            onClick={() =>
                                confirm(t('Delete this role?')) && router.delete(`/admin/roles/${role.uuid}`)
                            }
                        >
                            {t('Delete')}
                        </Button>
                    )
                }
            />
            <form onSubmit={submit} className="max-w-3xl space-y-6">
                <Card>
                    <div className="grid gap-4 p-5 sm:grid-cols-2">
                        <Field label={t('Name')} error={form.errors.name}>
                            <Input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} />
                        </Field>
                        <Field label={t('Description')} error={form.errors.description}>
                            <Input
                                value={form.data.description}
                                onChange={(e) => form.setData('description', e.target.value)}
                            />
                        </Field>
                    </div>
                </Card>
                {groups.map((group) => {
                    const keys = group.permissions.map((permission) => permission.key);
                    const all = keys.every((key) => granted.has(key));

                    return (
                        <Card key={group.label}>
                            <CardHeader
                                title={t(group.label)}
                                actions={
                                    <button
                                        type="button"
                                        className="text-xs font-semibold text-brand-600 hover:text-brand-800"
                                        onClick={() => toggle(keys, !all)}
                                    >
                                        {all ? t('Clear all') : t('Select all')}
                                    </button>
                                }
                            />
                            <div className="grid gap-3 p-5 sm:grid-cols-2">
                                {group.permissions.map((permission) => (
                                    <Checkbox
                                        key={permission.key}
                                        label={t(permission.label)}
                                        checked={granted.has(permission.key)}
                                        onChange={(on) => toggle([permission.key], on)}
                                    />
                                ))}
                            </div>
                        </Card>
                    );
                })}
                <p className="text-sm text-ink-500">
                    {t('Staff and roles are managed only by administrators, so no role can grant itself more.')}
                </p>
                <div className="flex justify-end">
                    <Button type="submit" disabled={form.processing}>
                        {role ? t('Save role') : t('Add role')}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}
