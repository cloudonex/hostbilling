import { Head, Link, router, useForm } from '@inertiajs/react';
import { type FormEvent, type ReactNode, useState } from 'react';

import { MessageFields, PriorityBadge, TicketThread } from '@/components/TicketThread';
import { Button, Card, CardHeader, cx, Field, Input, PageHeader, Select, StatusBadge } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useCan } from '@/lib/access';
import { formatDateTime } from '@/lib/format';
import { articleUrl, type HelpListed, useHelpSuggestions } from '@/lib/help';
import { useT } from '@/lib/i18n';
import { type Department, type Message, PRIORITIES, type Related, STATUSES, type Ticket } from '@/lib/tickets';

type Client = { uuid: string; name: string; email: string; company: string | null };
type Other = { uuid: string; number: string; subject: string; status: string };
type Canned = { uuid: string; title: string; body: string };

export default function Show({
    ticket,
    messages,
    related,
    client,
    others,
    canned,
    departments,
    staff,
    max_files,
    max_mb,
}: {
    ticket: Ticket;
    messages: Message[];
    related: Related | null;
    client: Client;
    others: Other[];
    canned: Canned[];
    departments: Department[];
    staff: { id: number; name: string }[];
    max_files: number;
    max_mb: number;
}) {
    const t = useT();
    const can = useCan();
    const base = `/admin/tickets/${ticket.uuid}`;
    const manage = can('tickets.manage');

    return (
        <AdminLayout>
            <Head title={`${ticket.number} · ${ticket.subject}`} />
            <Link href="/admin/tickets" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                {t('← Tickets')}
            </Link>
            <PageHeader
                title={ticket.subject}
                description={`${ticket.number} · ${ticket.department} · ${t('Opened :date', { date: formatDateTime(ticket.created_at) })}`}
                actions={
                    <div className="flex items-center gap-2">
                        <StatusBadge status={ticket.status} />
                        <PriorityBadge priority={ticket.priority} />
                    </div>
                }
            />
            <div className="grid gap-6 xl:grid-cols-3">
                <div className="space-y-6 xl:col-span-2">
                    <TicketThread messages={messages} base={base} viewer="staff" />
                    {manage && (
                        <ReplyForm base={base} canned={canned} client={client} maxFiles={max_files} maxMb={max_mb} />
                    )}
                </div>
                <div className="space-y-6">
                    {manage && (
                        <DetailsForm
                            // A reply can change the status and assignee: start again from what was saved.
                            key={`${ticket.status}-${ticket.assigned_to}-${ticket.priority}-${ticket.department_id}`}
                            base={base}
                            ticket={ticket}
                            departments={departments}
                            staff={staff}
                        />
                    )}
                    <Card className="space-y-2 p-5 text-sm">
                        <p className="text-xs font-semibold tracking-wide text-ink-500 uppercase">{t('Client')}</p>
                        {can('clients.view') ? (
                            <Link
                                href={`/admin/clients/${client.uuid}`}
                                className="block font-semibold hover:text-brand-700"
                            >
                                {client.name}
                            </Link>
                        ) : (
                            <p className="font-semibold">{client.name}</p>
                        )}
                        {client.company && <p>{client.company}</p>}
                        <p className="text-ink-500">{client.email}</p>
                        {related && (
                            <p className="pt-2">
                                <span className="text-ink-500">{t('Related to')}: </span>
                                {can(related.kind === 'service' ? 'services.view' : 'domains.view') ? (
                                    <Link
                                        href={`/admin/${related.kind === 'service' ? 'services' : 'domains'}/${related.uuid}`}
                                        className="font-medium text-brand-700 hover:underline"
                                    >
                                        {related.label}
                                    </Link>
                                ) : (
                                    related.label
                                )}
                            </p>
                        )}
                        {ticket.rating !== null && (
                            <p className="pt-2">
                                <span className="text-ink-500">{t('Rating')}: </span>
                                <span className="text-amber-500">{'★'.repeat(ticket.rating)}</span>
                                <span className="text-slate-300">{'★'.repeat(5 - ticket.rating)}</span>
                            </p>
                        )}
                    </Card>
                    {others.length > 0 && (
                        <Card>
                            <CardHeader
                                title={t('Other tickets')}
                                actions={
                                    <Link
                                        href={`/admin/tickets?client=${client.uuid}`}
                                        className="text-xs font-semibold text-brand-600 hover:text-brand-800"
                                    >
                                        {t('View all')}
                                    </Link>
                                }
                            />
                            <ul className="divide-y divide-slate-100">
                                {others.map((other) => (
                                    <li
                                        key={other.uuid}
                                        className="flex items-center justify-between gap-3 px-5 py-3 text-sm"
                                    >
                                        <Link
                                            href={`/admin/tickets/${other.uuid}`}
                                            className="min-w-0 hover:text-brand-700"
                                        >
                                            <span className="block truncate font-medium">{other.subject}</span>
                                            <span className="text-xs text-ink-500">{other.number}</span>
                                        </Link>
                                        <StatusBadge status={other.status} />
                                    </li>
                                ))}
                            </ul>
                        </Card>
                    )}
                    {manage && (
                        <Button
                            variant="ghost"
                            className="text-rose-600"
                            onClick={() =>
                                confirm(t('Delete this ticket and its files? This cannot be undone.')) &&
                                router.delete(base)
                            }
                        >
                            {t('Delete ticket')}
                        </Button>
                    )}
                </div>
            </div>
        </AdminLayout>
    );
}

function ReplyForm({
    base,
    canned,
    client,
    maxFiles,
    maxMb,
}: {
    base: string;
    canned: Canned[];
    client: Client;
    maxFiles: number;
    maxMb: number;
}) {
    const t = useT();
    const [mode, setMode] = useState<'reply' | 'note'>('reply');
    const form = useForm({ message: '', status: 'answered', attachments: [] as File[] });
    const note = mode === 'note';

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, internal: note, status: note ? null : data.status }));
        form.post(`${base}/replies`, {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => form.reset(),
        });
    }

    function append(text: string) {
        form.setData('message', form.data.message ? `${form.data.message}\n\n${text}` : text);
    }

    function insert(key: string) {
        const reply = canned.find((option) => option.uuid === key);
        if (!reply) return;
        append(reply.body.replaceAll('{client}', client.name.split(' ')[0] ?? client.name));
    }

    return (
        <Card className={cx(note && 'border-amber-200')}>
            <div className="flex gap-1 border-b border-slate-100 px-5 pt-3" role="tablist">
                {(
                    [
                        ['reply', t('Reply to client')],
                        ['note', t('Internal note')],
                    ] as const
                ).map(([value, label]) => (
                    <button
                        key={value}
                        type="button"
                        role="tab"
                        aria-selected={mode === value}
                        onClick={() => setMode(value)}
                        className={cx(
                            '-mb-px border-b-2 px-3 py-2 text-sm font-semibold',
                            mode === value
                                ? value === 'note'
                                    ? 'border-amber-500 text-amber-800'
                                    : 'border-brand-600 text-brand-700'
                                : 'border-transparent text-ink-500 hover:text-ink-900',
                        )}
                    >
                        {label}
                    </button>
                ))}
            </div>
            <form onSubmit={submit} className={cx('space-y-4 p-5', note && 'bg-amber-50/50')}>
                <MessageFields
                    message={form.data.message}
                    onMessage={(message) => form.setData('message', message)}
                    files={form.data.attachments}
                    onFiles={(files) => form.setData('attachments', files)}
                    errors={form.errors}
                    allowFiles
                    maxFiles={maxFiles}
                    maxMb={maxMb}
                    label={note ? t('Note for the staff') : t('Your reply')}
                    tools={
                        !note && (
                            <>
                                {canned.length > 0 && (
                                    <Select
                                        aria-label={t('Insert a canned reply')}
                                        className="h-8 !w-56 text-xs"
                                        value=""
                                        onChange={(e) => insert(e.target.value)}
                                    >
                                        <option value="">{t('Insert a canned reply…')}</option>
                                        {canned.map((reply) => (
                                            <option key={reply.uuid} value={reply.uuid}>
                                                {reply.title}
                                            </option>
                                        ))}
                                    </Select>
                                )}
                                <ArticleLinkPicker onPick={append} />
                            </>
                        )
                    }
                />
                <div className="flex flex-wrap items-center justify-end gap-3">
                    {note ? (
                        <p className="me-auto text-xs text-amber-800">
                            {t('Only staff see notes. The client is not emailed.')}
                        </p>
                    ) : (
                        <label className="flex items-center gap-2 text-sm text-ink-700">
                            {t('Then set status to')}
                            <Select
                                className="h-9 !w-40"
                                value={form.data.status}
                                onChange={(e) => form.setData('status', e.target.value)}
                            >
                                {(['answered', 'in_progress', 'on_hold', 'closed'] as const).map((status) => (
                                    <option key={status} value={status}>
                                        {t(STATUSES[status])}
                                    </option>
                                ))}
                            </Select>
                        </label>
                    )}
                    <Button type="submit" disabled={form.processing}>
                        {note ? t('Add note') : t('Send reply')}
                    </Button>
                </div>
            </form>
        </Card>
    );
}

function DetailsForm({
    base,
    ticket,
    departments,
    staff,
}: {
    base: string;
    ticket: Ticket;
    departments: Department[];
    staff: { id: number; name: string }[];
}) {
    const t = useT();
    const form = useForm({
        department_id: ticket.department_id,
        priority: ticket.priority,
        status: ticket.status,
        assigned_to: ticket.assigned_to ? String(ticket.assigned_to) : '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, assigned_to: data.assigned_to ? Number(data.assigned_to) : null }));
        form.put(base, { preserveScroll: true });
    }

    return (
        <Card>
            <CardHeader title={t('Ticket details')} />
            <form onSubmit={submit} className="space-y-3 p-5">
                <Row label={t('Status')} error={form.errors.status}>
                    <Select value={form.data.status} onChange={(e) => form.setData('status', e.target.value)}>
                        {Object.entries(STATUSES).map(([value, label]) => (
                            <option key={value} value={value}>
                                {t(label)}
                            </option>
                        ))}
                    </Select>
                </Row>
                <Row label={t('Priority')} error={form.errors.priority}>
                    <Select value={form.data.priority} onChange={(e) => form.setData('priority', e.target.value)}>
                        {Object.entries(PRIORITIES).map(([value, label]) => (
                            <option key={value} value={value}>
                                {t(label)}
                            </option>
                        ))}
                    </Select>
                </Row>
                <Row label={t('Department')} error={form.errors.department_id}>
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
                </Row>
                <Row label={t('Assigned to')} error={form.errors.assigned_to}>
                    <Select value={form.data.assigned_to} onChange={(e) => form.setData('assigned_to', e.target.value)}>
                        <option value="">{t('Unassigned')}</option>
                        {staff.map((member) => (
                            <option key={member.id} value={member.id}>
                                {member.name}
                            </option>
                        ))}
                    </Select>
                </Row>
                <div className="flex justify-end pt-1">
                    <Button type="submit" size="sm" disabled={form.processing || !form.isDirty}>
                        {t('Save')}
                    </Button>
                </div>
            </form>
        </Card>
    );
}

function Row({ label, error, children }: { label: string; error?: string; children: ReactNode }) {
    return (
        <Field label={label} error={error}>
            {children}
        </Field>
    );
}

/** Finds a help centre article and adds its link to the reply. */
function ArticleLinkPicker({ onPick }: { onPick: (text: string) => void }) {
    const t = useT();
    const [open, setOpen] = useState(false);
    const [query, setQuery] = useState('');
    const { results, loading } = useHelpSuggestions(query, 2);

    function pick(article: HelpListed) {
        onPick(`${article.title}: ${window.location.origin}${articleUrl(article.slug)}`);
        setOpen(false);
        setQuery('');
    }

    return (
        <div className="relative">
            <Button type="button" variant="secondary" size="sm" className="h-8 text-xs" onClick={() => setOpen(!open)}>
                {t('Link an article')}
            </Button>
            {open && (
                <div className="absolute bottom-full z-20 mb-2 w-80 rounded-xl border border-slate-200 bg-white p-3 shadow-xl">
                    <Input
                        autoFocus
                        value={query}
                        onChange={(e) => setQuery(e.target.value)}
                        onKeyDown={(e) => e.key === 'Escape' && setOpen(false)}
                        placeholder={t('Search the help centre')}
                        className="h-9 text-sm"
                    />
                    <ul className="mt-2 max-h-64 overflow-y-auto">
                        {results.map((article) => (
                            <li key={article.slug}>
                                <button
                                    type="button"
                                    onClick={() => pick(article)}
                                    className="block w-full rounded-lg px-2 py-1.5 text-start text-sm hover:bg-slate-50"
                                >
                                    <span className="block font-medium">{article.title}</span>
                                    <span className="block text-xs text-ink-500">
                                        {article.category} › {article.section}
                                    </span>
                                </button>
                            </li>
                        ))}
                    </ul>
                    {query.trim().length >= 2 && !loading && results.length === 0 && (
                        <p className="px-2 py-1.5 text-xs text-ink-500">{t('No articles match')}</p>
                    )}
                </div>
            )}
        </div>
    );
}
