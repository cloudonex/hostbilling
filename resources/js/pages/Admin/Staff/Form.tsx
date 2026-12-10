import { Head, Link, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Card, CardHeader, Field, Input, PageHeader, Select } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

type Member = { uuid: string; name: string; email: string; status: string; role_id: number | null };
type RoleOption = { id: number; name: string; administrator: boolean };

export default function Form({ member, roles }: { member: Member | null; roles: RoleOption[] }) {
    const t = useT();
    const { auth } = usePage<SharedProps>().props;
    const self = member !== null && member.email === auth.user?.email;
    const form = useForm({
        name: member?.name ?? '',
        email: member?.email ?? '',
        password: '',
        role_id: member?.role_id ?? roles.find((role) => !role.administrator)?.id ?? roles[0]?.id ?? 0,
        status: member?.status ?? 'active',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, password: data.password || null }));
        if (member) form.put(`/admin/staff/${member.uuid}`);
        else form.post('/admin/staff');
    }

    const chosen = roles.find((role) => role.id === Number(form.data.role_id));

    return (
        <AdminLayout>
            <Head title={member ? member.name : t('Add staff')} />
            <Link href="/admin/staff" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                {t('← Staff')}
            </Link>
            <PageHeader title={member ? member.name : t('Add staff')} />
            <form onSubmit={submit} className="max-w-2xl space-y-6">
                <Card>
                    <CardHeader title={t('Account')} />
                    <div className="grid gap-4 p-5 sm:grid-cols-2">
                        <Field label={t('Full name')} error={form.errors.name}>
                            <Input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} />
                        </Field>
                        <Field label={t('Email')} error={form.errors.email}>
                            <Input
                                type="email"
                                value={form.data.email}
                                onChange={(e) => form.setData('email', e.target.value)}
                            />
                        </Field>
                        <Field
                            label={member ? t('New password') : t('Password')}
                            error={form.errors.password}
                            hint={
                                member
                                    ? t('Leave blank to keep the current password.')
                                    : t('At least 10 characters. Share it with them safely.')
                            }
                            className="sm:col-span-2"
                        >
                            <Input
                                type="password"
                                autoComplete="new-password"
                                value={form.data.password}
                                onChange={(e) => form.setData('password', e.target.value)}
                            />
                        </Field>
                    </div>
                </Card>
                <Card>
                    <CardHeader title={t('Access')} />
                    <div className="grid gap-4 p-5 sm:grid-cols-2">
                        <Field
                            label={t('Role')}
                            error={form.errors.role_id}
                            hint={
                                chosen?.administrator
                                    ? t('Full access, including staff and roles.')
                                    : t('Roles and their permissions are on the Roles tab.')
                            }
                        >
                            <Select
                                value={String(form.data.role_id)}
                                disabled={self}
                                onChange={(e) => form.setData('role_id', Number(e.target.value))}
                            >
                                {roles.map((role) => (
                                    <option key={role.id} value={role.id}>
                                        {role.name}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Field
                            label={t('Status')}
                            error={form.errors.status}
                            hint={t("Switched-off staff can't sign in.")}
                        >
                            <Select
                                value={form.data.status}
                                disabled={self}
                                onChange={(e) => form.setData('status', e.target.value)}
                            >
                                <option value="active">{t('Active')}</option>
                                <option value="inactive">{t('Switched off')}</option>
                            </Select>
                        </Field>
                        {self && (
                            <p className="text-xs text-ink-500 sm:col-span-2">
                                {t("You can't change your own role or switch yourself off.")}
                            </p>
                        )}
                    </div>
                </Card>
                <div className="flex justify-end">
                    <Button type="submit" disabled={form.processing}>
                        {member ? t('Save') : t('Add staff')}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}
