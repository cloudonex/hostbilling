import { Head, Link } from '@inertiajs/react';

import StaffTabs from '@/components/StaffTabs';
import { ButtonLink, Card, cx, Empty, PageHeader, StatusBadge, Table, Td, Th } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDateTime } from '@/lib/format';
import { useT } from '@/lib/i18n';

type StaffRow = {
    uuid: string;
    name: string;
    email: string;
    status: string;
    role: string | null;
    administrator: boolean;
    last_seen: string | null;
};

export default function Index({ staff }: { staff: StaffRow[] }) {
    const t = useT();

    return (
        <AdminLayout>
            <Head title={t('Staff')} />
            <PageHeader
                title={t('Staff & roles')}
                description={t('Everyone who signs in to the admin panel, and what their role lets them do.')}
                actions={<ButtonLink href="/admin/staff/create">{t('Add staff')}</ButtonLink>}
            />
            <StaffTabs current="staff" />
            <Card>
                {staff.length === 0 ? (
                    <Empty title={t('No staff yet')} />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Name')}</Th>
                                <Th>{t('Role')}</Th>
                                <Th>{t('Last change')}</Th>
                                <Th>{t('Status')}</Th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {staff.map((member) => (
                                <tr key={member.uuid} className="hover:bg-slate-50">
                                    <Td>
                                        <Link
                                            href={`/admin/staff/${member.uuid}/edit`}
                                            className="font-semibold hover:text-brand-700"
                                        >
                                            {member.name}
                                        </Link>
                                        <p className="text-xs text-ink-500">{member.email}</p>
                                    </Td>
                                    <Td>
                                        <span
                                            className={cx(
                                                'inline-flex rounded-full px-2 py-0.5 text-xs font-semibold',
                                                member.administrator
                                                    ? 'bg-brand-50 text-brand-700'
                                                    : 'bg-slate-100 text-ink-700',
                                            )}
                                        >
                                            {member.role ?? t('No role')}
                                        </span>
                                    </Td>
                                    <Td className="text-ink-500">
                                        {member.last_seen ? formatDateTime(member.last_seen) : '—'}
                                    </Td>
                                    <Td>
                                        <StatusBadge status={member.status} />
                                    </Td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
            </Card>
        </AdminLayout>
    );
}
