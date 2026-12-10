import { Head, Link, router } from '@inertiajs/react';

import ListFilters from '@/components/ListFilters';
import { PriorityBadge } from '@/components/TicketThread';
import {
    ButtonLink,
    Card,
    cx,
    Empty,
    PageHeader,
    Pagination,
    Select,
    StatusBadge,
    Table,
    Td,
    Th,
} from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useCan } from '@/lib/access';
import { formatDateTime } from '@/lib/format';
import { tk, useT } from '@/lib/i18n';
import { AWAITING, type Department } from '@/lib/tickets';
import type { Meta } from '@/types';

type TicketRow = {
    uuid: string;
    number: string;
    subject: string;
    department: string;
    client: string;
    client_company: string | null;
    status: string;
    priority: string;
    assignee: string | null;
    last_reply_at: string;
};

type TicketMeta = Meta & { department: number | null; assigned: string | null; client: string | null };

export default function Index({
    tickets,
    meta,
    counts,
    departments,
    staff,
}: {
    tickets: TicketRow[];
    meta: TicketMeta;
    counts: Record<string, number>;
    departments: Department[];
    staff: { id: number; name: string }[];
}) {
    const t = useT();
    const can = useCan();
    const extra = {
        department: meta.department ? String(meta.department) : null,
        assigned: meta.assigned,
        client: meta.client,
    };
    const filter = (changes: Record<string, string | null>) => {
        const query = Object.fromEntries(
            Object.entries({ ...extra, q: meta.q, status: meta.status, ...changes }).filter(([, value]) => value),
        );
        router.get('/admin/tickets', query as Record<string, string>, { preserveState: true });
    };
    const awaiting = (counts.open ?? 0) + (counts.customer_reply ?? 0);

    return (
        <AdminLayout>
            <Head title={t('Tickets')} />
            <PageHeader
                title={t('Tickets')}
                description={
                    awaiting > 0
                        ? t(':count ticket(s) waiting for a reply.', { count: awaiting })
                        : t('Everyone has an answer.')
                }
                actions={
                    can('tickets.manage') && <ButtonLink href="/admin/tickets/create">{t('Open ticket')}</ButtonLink>
                }
            />
            <Card>
                <ListFilters
                    path="/admin/tickets"
                    meta={meta}
                    statuses={['awaiting', 'open', 'customer_reply', 'answered', 'in_progress', 'on_hold', 'closed']}
                    labels={{ awaiting: tk('Awaiting reply') }}
                    extra={extra}
                />
                <div className="flex flex-wrap items-center gap-3 border-b border-slate-100 px-5 py-3 [&>select]:w-48">
                    <Select
                        aria-label={t('Department')}
                        className="h-9"
                        value={meta.department ?? ''}
                        onChange={(e) => filter({ department: e.target.value || null, page: null })}
                    >
                        <option value="">{t('All departments')}</option>
                        {departments.map((department) => (
                            <option key={department.id} value={department.id}>
                                {department.name}
                            </option>
                        ))}
                    </Select>
                    <Select
                        aria-label={t('Assigned to')}
                        className="h-9"
                        value={meta.assigned ?? ''}
                        onChange={(e) => filter({ assigned: e.target.value || null, page: null })}
                    >
                        <option value="">{t('Anyone')}</option>
                        <option value="me">{t('Me')}</option>
                        <option value="unassigned">{t('Unassigned')}</option>
                        {staff.map((member) => (
                            <option key={member.id} value={member.id}>
                                {member.name}
                            </option>
                        ))}
                    </Select>
                    {meta.client && (
                        <button
                            type="button"
                            className="text-xs font-semibold text-brand-600 hover:text-brand-800"
                            onClick={() => filter({ client: null })}
                        >
                            {t('Show every client')}
                        </button>
                    )}
                </div>
                {tickets.length === 0 ? (
                    <Empty title={t('No tickets found')} />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Ticket')}</Th>
                                <Th>{t('Client')}</Th>
                                <Th>{t('Department')}</Th>
                                <Th>{t('Priority')}</Th>
                                <Th>{t('Assigned to')}</Th>
                                <Th>{t('Last update')}</Th>
                                <Th>{t('Status')}</Th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {tickets.map((ticket) => (
                                <tr
                                    key={ticket.uuid}
                                    className={cx(
                                        'hover:bg-slate-50',
                                        AWAITING.includes(ticket.status) && 'bg-amber-50/40',
                                    )}
                                >
                                    <Td>
                                        <Link
                                            href={`/admin/tickets/${ticket.uuid}`}
                                            className="font-semibold hover:text-brand-700"
                                        >
                                            {ticket.subject}
                                        </Link>
                                        <p className="text-xs text-ink-500">{ticket.number}</p>
                                    </Td>
                                    <Td>
                                        {ticket.client}
                                        {ticket.client_company && (
                                            <p className="text-xs text-ink-500">{ticket.client_company}</p>
                                        )}
                                    </Td>
                                    <Td>{ticket.department}</Td>
                                    <Td>
                                        <PriorityBadge priority={ticket.priority} />
                                    </Td>
                                    <Td className={ticket.assignee ? '' : 'text-slate-400'}>
                                        {ticket.assignee ?? t('Unassigned')}
                                    </Td>
                                    <Td className="text-ink-500">{formatDateTime(ticket.last_reply_at)}</Td>
                                    <Td>
                                        <StatusBadge status={ticket.status} />
                                    </Td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
                <Pagination meta={meta} path="/admin/tickets" extra={extra} />
            </Card>
        </AdminLayout>
    );
}
