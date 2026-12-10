import { Head, Link } from '@inertiajs/react';

import StaffTabs from '@/components/StaffTabs';
import { ButtonLink, Card, PageHeader } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';

export type PermissionGroup = { label: string; permissions: { key: string; label: string }[] };

type RoleRow = {
    uuid: string;
    name: string;
    description: string | null;
    permissions: string[];
    administrator: boolean;
    members: number;
};

export default function Index({ roles, groups }: { roles: RoleRow[]; groups: PermissionGroup[] }) {
    const t = useT();
    const total = groups.reduce((sum, group) => sum + group.permissions.length, 0);

    return (
        <AdminLayout>
            <Head title={t('Roles')} />
            <PageHeader
                title={t('Staff & roles')}
                description={t('Everyone who signs in to the admin panel, and what their role lets them do.')}
                actions={<ButtonLink href="/admin/roles/create">{t('Add role')}</ButtonLink>}
            />
            <StaffTabs current="roles" />
            <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
                {roles.map((role) => {
                    const body = (
                        <>
                            <div className="flex items-start justify-between gap-3">
                                <p className="font-semibold">{role.name}</p>
                                <span className="shrink-0 text-xs text-ink-500">
                                    {t(':count staff', { count: role.members })}
                                </span>
                            </div>
                            {role.description && <p className="mt-1 text-sm text-ink-500">{role.description}</p>}
                            <p className="mt-3 text-xs font-semibold text-brand-700">
                                {role.administrator
                                    ? t('Everything, including staff and roles')
                                    : t(':count of :total permissions', {
                                          count: role.permissions.length,
                                          total,
                                      })}
                            </p>
                        </>
                    );

                    return (
                        <Card key={role.uuid} className="p-5">
                            {role.administrator ? (
                                body
                            ) : (
                                <Link href={`/admin/roles/${role.uuid}/edit`} className="block hover:opacity-80">
                                    {body}
                                </Link>
                            )}
                        </Card>
                    );
                })}
            </div>
        </AdminLayout>
    );
}
