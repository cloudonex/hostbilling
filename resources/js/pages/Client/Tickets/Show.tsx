import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { MessageFields, PriorityBadge, TicketThread } from '@/components/TicketThread';
import { Button, Card, CardHeader, cx, PageHeader, StatusBadge } from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { formatDateTime } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Message, Related, Ticket } from '@/lib/tickets';

export default function Show({
    ticket,
    messages,
    related,
    attachments,
    max_files,
    max_mb,
}: {
    ticket: Ticket;
    messages: Message[];
    related: Related | null;
    attachments: boolean;
    max_files: number;
    max_mb: number;
}) {
    const t = useT();
    const base = `/client/tickets/${ticket.uuid}`;
    const closed = ticket.status === 'closed';
    const form = useForm({ message: '', attachments: [] as File[] });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`${base}/replies`, { forceFormData: true, preserveScroll: true, onSuccess: () => form.reset() });
    }

    return (
        <ClientLayout>
            <Head title={`${ticket.number} · ${ticket.subject}`} />
            <Link href="/client/tickets" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                {t('← Support tickets')}
            </Link>
            <PageHeader
                title={ticket.subject}
                description={`${ticket.number} · ${ticket.department}`}
                actions={
                    !closed && (
                        <Button
                            variant="secondary"
                            onClick={() =>
                                confirm(t('Close this ticket?')) &&
                                router.post(`${base}/closure`, {}, { preserveScroll: true })
                            }
                        >
                            {t('Close ticket')}
                        </Button>
                    )
                }
            />
            <div className="grid gap-6 xl:grid-cols-3">
                <div className="space-y-6 xl:col-span-2">
                    <TicketThread messages={messages} base={base} viewer="client" />
                    <Card>
                        <CardHeader
                            title={t('Reply')}
                            description={closed ? t('This ticket is closed. Replying opens it again.') : undefined}
                        />
                        <form onSubmit={submit} className="space-y-4 p-5">
                            <MessageFields
                                message={form.data.message}
                                onMessage={(message) => form.setData('message', message)}
                                files={form.data.attachments}
                                onFiles={(files) => form.setData('attachments', files)}
                                errors={form.errors}
                                allowFiles={attachments}
                                maxFiles={max_files}
                                maxMb={max_mb}
                                label={t('Your reply')}
                            />
                            <div className="flex justify-end">
                                <Button type="submit" disabled={form.processing}>
                                    {t('Send reply')}
                                </Button>
                            </div>
                        </form>
                    </Card>
                </div>
                <div className="space-y-6">
                    <Card className="space-y-3 p-5 text-sm">
                        <Detail label={t('Status')}>
                            <StatusBadge status={ticket.status} />
                        </Detail>
                        <Detail label={t('Priority')}>
                            <PriorityBadge priority={ticket.priority} />
                        </Detail>
                        <Detail label={t('Department')}>{ticket.department}</Detail>
                        {related && (
                            <Detail label={t('Related to')}>
                                <Link
                                    href={`/client/${related.kind === 'service' ? 'services' : 'domains'}/${related.uuid}`}
                                    className="font-medium text-brand-700 hover:underline"
                                >
                                    {related.label}
                                </Link>
                            </Detail>
                        )}
                        <Detail label={t('Opened')}>{formatDateTime(ticket.created_at)}</Detail>
                        <Detail label={t('Last update')}>{formatDateTime(ticket.last_reply_at)}</Detail>
                    </Card>
                    {closed && <RateTicket base={base} rating={ticket.rating} />}
                </div>
            </div>
        </ClientLayout>
    );
}

function Detail({ label, children }: { label: string; children: React.ReactNode }) {
    return (
        <div className="flex items-center justify-between gap-3">
            <span className="text-ink-500">{label}</span>
            <span className="text-end">{children}</span>
        </div>
    );
}

function RateTicket({ base, rating }: { base: string; rating: number | null }) {
    const t = useT();

    return (
        <Card className="p-5">
            <p className="text-sm font-semibold">{t('How did we do?')}</p>
            <p className="mt-1 text-xs text-ink-500">{t('Rate the help you got on this ticket.')}</p>
            <div className="mt-3 flex gap-1" role="radiogroup" aria-label={t('Rating')}>
                {[1, 2, 3, 4, 5].map((value) => (
                    <button
                        key={value}
                        type="button"
                        role="radio"
                        aria-checked={rating === value}
                        aria-label={t(':count out of 5', { count: value })}
                        onClick={() => router.post(`${base}/rating`, { rating: value }, { preserveScroll: true })}
                        className={cx(
                            'text-2xl leading-none transition',
                            rating !== null && value <= rating
                                ? 'text-amber-400'
                                : 'text-slate-300 hover:text-amber-300',
                        )}
                    >
                        ★
                    </button>
                ))}
            </div>
        </Card>
    );
}
