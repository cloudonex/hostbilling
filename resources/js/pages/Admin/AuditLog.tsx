import { Head, Link } from '@inertiajs/react';

import ListFilters from '@/components/ListFilters';
import { Card, Empty, PageHeader, Pagination, Table, Td, Th } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDateTime } from '@/lib/format';
import { tk, useT } from '@/lib/i18n';
import type { Meta } from '@/types';

type Entry = {
    id: number;
    actor_id: number | null;
    actor_name: string;
    actor_email: string;
    client_id: number | null;
    client_uuid: string | null;
    client_name: string | null;
    action: string;
    description: string;
    subject: string | null;
    detail: string | null;
    method: string;
    path: string;
    ip: string | null;
    user_agent: string | null;
    created_at: string;
};

export default function AuditLog({ entries, meta }: { entries: Entry[]; meta: Meta }) {
    const t = useT();

    return (
        <AdminLayout>
            <Head title={t('Audit log')} />
            <PageHeader
                title={t('Audit log')}
                description={t(
                    'Every change made by staff, including while signed in as a client. What was typed into forms is never stored.',
                )}
            />
            <Card>
                <ListFilters
                    path="/admin/audit-log"
                    meta={meta}
                    statuses={['sign_ins', 'as_client']}
                    labels={{ sign_ins: tk('Sign-ins'), as_client: tk('As a client') }}
                />
                {entries.length === 0 ? (
                    <Empty title={t('Nothing recorded yet')} />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('When')}</Th>
                                <Th>{t('Who')}</Th>
                                <Th>{t('What')}</Th>
                                <Th>{t('From')}</Th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {entries.map((entry) => (
                                <tr key={entry.id} className="align-top hover:bg-slate-50">
                                    <Td className="whitespace-nowrap">{formatDateTime(entry.created_at)}</Td>
                                    <Td>
                                        <p className="font-semibold">{entry.actor_name}</p>
                                        <p className="text-xs text-ink-500">{entry.actor_email}</p>
                                        {entry.client_name && (
                                            <p className="mt-1 inline-block rounded bg-amber-100 px-1.5 py-0.5 text-xs font-medium text-amber-900">
                                                {entry.client_id ? (
                                                    <Link
                                                        href={`/admin/clients/${entry.client_uuid}`}
                                                        className="hover:underline"
                                                    >
                                                        {t('as :client', { client: entry.client_name })}
                                                    </Link>
                                                ) : (
                                                    t('as :client', { client: entry.client_name })
                                                )}
                                            </p>
                                        )}
                                    </Td>
                                    <Td>
                                        <p>
                                            {t(entry.description)}
                                            {entry.subject && <span className="font-semibold">: {entry.subject}</span>}
                                        </p>
                                        {entry.detail && <p className="text-xs text-ink-700">{entry.detail}</p>}
                                        <p className="font-mono text-xs text-ink-500">
                                            {entry.method} {entry.path}
                                        </p>
                                    </Td>
                                    <Td>
                                        <p className="font-mono text-xs">{entry.ip ?? '—'}</p>
                                        {entry.user_agent && (
                                            <p
                                                className="max-w-56 truncate text-xs text-ink-500"
                                                title={entry.user_agent}
                                            >
                                                {entry.user_agent}
                                            </p>
                                        )}
                                    </Td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
                <Pagination meta={meta} path="/admin/audit-log" />
            </Card>
        </AdminLayout>
    );
}
