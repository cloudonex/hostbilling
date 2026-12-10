import { Head, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import SupportTabs from '@/components/SupportTabs';
import { Button, Card, Empty, Field, Input, Modal, PageHeader, Textarea } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';

type Reply = { uuid: string; title: string; body: string; updated_at: string };

export default function CannedReplies({ replies }: { replies: Reply[] }) {
    const t = useT();
    const [editing, setEditing] = useState<Reply | 'new' | null>(null);

    return (
        <AdminLayout>
            <Head title={t('Canned replies')} />
            <PageHeader
                title={t('Departments & replies')}
                description={t('Where tickets go, and the answers your team uses most.')}
                actions={<Button onClick={() => setEditing('new')}>{t('Add canned reply')}</Button>}
            />
            <SupportTabs current="canned" />
            {replies.length === 0 ? (
                <Card>
                    <Empty
                        title={t('No canned replies yet')}
                        description={t('Save answers you give often, then insert them into a reply in one click.')}
                    />
                </Card>
            ) : (
                <div className="grid gap-4 md:grid-cols-2">
                    {replies.map((reply) => (
                        <Card key={reply.uuid} className="p-5">
                            <button
                                type="button"
                                className="block w-full text-start hover:opacity-80"
                                onClick={() => setEditing(reply)}
                            >
                                <p className="font-semibold">{reply.title}</p>
                                <p className="mt-2 line-clamp-3 text-sm whitespace-pre-wrap text-ink-500">
                                    {reply.body}
                                </p>
                            </button>
                        </Card>
                    ))}
                </div>
            )}
            {editing && <ReplyModal reply={editing === 'new' ? null : editing} onClose={() => setEditing(null)} />}
        </AdminLayout>
    );
}

function ReplyModal({ reply, onClose }: { reply: Reply | null; onClose: () => void }) {
    const t = useT();
    const form = useForm({ title: reply?.title ?? '', body: reply?.body ?? '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        const options = { preserveScroll: true, onSuccess: onClose };
        if (reply) form.put(`/admin/canned-replies/${reply.uuid}`, options);
        else form.post('/admin/canned-replies', options);
    }

    return (
        <Modal open wide onClose={onClose} title={reply ? reply.title : t('Add canned reply')}>
            <form onSubmit={submit} className="space-y-4">
                <Field label={t('Title')} error={form.errors.title}>
                    <Input value={form.data.title} onChange={(e) => form.setData('title', e.target.value)} />
                </Field>
                <Field
                    label={t('Reply')}
                    error={form.errors.body}
                    hint={t('{client} becomes the client’s first name.')}
                >
                    <Textarea rows={10} value={form.data.body} onChange={(e) => form.setData('body', e.target.value)} />
                </Field>
                <div className="flex items-center justify-between">
                    {reply ? (
                        <Button
                            type="button"
                            variant="ghost"
                            className="text-rose-600"
                            onClick={() =>
                                confirm(t('Delete this canned reply?')) &&
                                router.delete(`/admin/canned-replies/${reply.uuid}`, { onSuccess: onClose })
                            }
                        >
                            {t('Delete')}
                        </Button>
                    ) : (
                        <span />
                    )}
                    <Button type="submit" disabled={form.processing}>
                        {reply ? t('Save') : t('Add canned reply')}
                    </Button>
                </div>
            </form>
        </Modal>
    );
}
