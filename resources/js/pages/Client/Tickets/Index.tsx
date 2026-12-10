import { Head, Link } from '@inertiajs/react';

import { PriorityBadge } from '@/components/TicketThread';
import { ButtonLink, Card, Empty, PageHeader, StatusBadge, Table, Td, Th } from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { formatDateTime } from '@/lib/format';
import { useT } from '@/lib/i18n';

type TicketRow = {
    uuid: string;
    number: string;
    subject: string;
    department: string;
    status: string;
    priority: string;
    last_reply_at: string;
};

export default function Index({ tickets }: { tickets: TicketRow[] }) {
    const t = useT();

    return (
        <ClientLayout>
            <Head title={t('Support tickets')} />
            <PageHeader
                title={t('Support tickets')}
                description={t('Ask our team for help and follow the conversation here.')}
                actions={<ButtonLink href="/client/tickets/create">{t('Open ticket')}</ButtonLink>}
            />
            <Card>
                {tickets.length === 0 ? (
                    <Empty
                        title={t('No tickets yet')}
                        description={t('Open a ticket whenever you need a hand.')}
                        action={<ButtonLink href="/client/tickets/create">{t('Open ticket')}</ButtonLink>}
                    />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Ticket')}</Th>
                                <Th>{t('Department')}</Th>
                                <Th>{t('Priority')}</Th>
                                <Th>{t('Last update')}</Th>
                                <Th>{t('Status')}</Th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {tickets.map((ticket) => (
                                <tr key={ticket.uuid} className="hover:bg-slate-50">
                                    <Td>
                                        <Link
                                            href={`/client/tickets/${ticket.uuid}`}
                                            className="font-semibold hover:text-brand-700"
                                        >
                                            {ticket.subject}
                                        </Link>
                                        <p className="text-xs text-ink-500">{ticket.number}</p>
                                    </Td>
                                    <Td>{ticket.department}</Td>
                                    <Td>
                                        <PriorityBadge priority={ticket.priority} />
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
            </Card>
        </ClientLayout>
    );
}
