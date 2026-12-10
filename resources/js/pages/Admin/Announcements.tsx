import { Head, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import MarkdownEditor from '@/components/MarkdownEditor';
import {
    Button,
    Card,
    Checkbox,
    Empty,
    Field,
    Input,
    Modal,
    PageHeader,
    StatusBadge,
    Table,
    Td,
    Th,
} from '@/components/ui';
import TranslationsCard, {
    type ContentLanguage,
    draftsFrom,
    draftsToPayload,
    type TranslationField,
} from '@/components/TranslationsCard';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDate } from '@/lib/format';
import { useT } from '@/lib/i18n';

type AnnouncementRow = {
    id: number;
    uuid: string;
    slug: string;
    title: string;
    body: string;
    published: boolean;
    published_at: string;
    translations: Record<string, Record<string, unknown>>;
};

export default function Announcements({
    announcements,
    content_languages,
}: {
    announcements: AnnouncementRow[];
    content_languages: ContentLanguage[];
}) {
    const t = useT();
    const [editing, setEditing] = useState<AnnouncementRow | 'new' | null>(null);

    return (
        <AdminLayout>
            <Head title={t('Announcements')} />
            <PageHeader
                title={t('Announcements')}
                description={t('News for your customers: maintenance windows, new locations, price changes.')}
                actions={<Button onClick={() => setEditing('new')}>{t('New announcement')}</Button>}
            />
            <Card>
                {announcements.length === 0 ? (
                    <Empty title={t('No announcements yet')} />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Title')}</Th>
                                <Th>{t('Published')}</Th>
                                <Th>{t('Status')}</Th>
                                <Th />
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {announcements.map((row) => (
                                <tr key={row.id}>
                                    <Td className="font-semibold">{row.title}</Td>
                                    <Td>{formatDate(row.published_at)}</Td>
                                    <Td>
                                        <StatusBadge status={row.published ? 'published' : 'draft'} />
                                    </Td>
                                    <Td className="text-end whitespace-nowrap">
                                        <a
                                            href={`/announcements/${row.slug}`}
                                            target="_blank"
                                            rel="noreferrer"
                                            className="px-3 text-xs font-semibold text-brand-600"
                                        >
                                            {t('View')}
                                        </a>
                                        <Button variant="ghost" size="sm" onClick={() => setEditing(row)}>
                                            {t('Edit')}
                                        </Button>
                                        <Button
                                            variant="ghost"
                                            size="sm"
                                            onClick={() =>
                                                window.confirm(t('Delete ":title"?', { title: row.title })) &&
                                                router.delete(`/admin/announcements/${row.uuid}`)
                                            }
                                        >
                                            {t('Delete')}
                                        </Button>
                                    </Td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
            </Card>
            {editing && (
                <AnnouncementForm
                    key={editing === 'new' ? 'new' : editing.id}
                    announcement={editing === 'new' ? null : editing}
                    languages={content_languages}
                    onClose={() => setEditing(null)}
                />
            )}
        </AdminLayout>
    );
}

function AnnouncementForm({
    announcement,
    languages,
    onClose,
}: {
    announcement: AnnouncementRow | null;
    languages: ContentLanguage[];
    onClose: () => void;
}) {
    const t = useT();
    const fields: TranslationField[] = [
        { key: 'title', label: t('Title'), original: announcement?.title },
        { key: 'body', label: t('Message'), kind: 'markdown' },
    ];
    const form = useForm({
        translations: draftsFrom(announcement?.translations, fields),
        title: announcement?.title ?? '',
        body: announcement?.body ?? '',
        published: announcement?.published ?? true,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        const options = { onSuccess: onClose };
        form.transform((data) => ({ ...data, translations: draftsToPayload(data.translations, fields) }));
        if (announcement) form.put(`/admin/announcements/${announcement.uuid}`, options);
        else form.post('/admin/announcements', options);
    }

    return (
        <Modal open onClose={onClose} title={announcement ? t('Edit announcement') : t('New announcement')} wide>
            <form onSubmit={submit} className="space-y-4">
                <Field label={t('Title')} error={form.errors.title}>
                    <Input
                        value={form.data.title}
                        onChange={(event) => form.setData('title', event.target.value)}
                        autoFocus
                    />
                </Field>
                <div>
                    <p className="mb-1.5 text-sm font-medium text-ink-700">{t('Message')}</p>
                    <MarkdownEditor
                        value={form.data.body}
                        onChange={(body) => form.setData('body', body)}
                        placeholder={t("What's new?")}
                    />
                </div>
                {languages.length > 0 && (
                    <details className="rounded-xl border border-slate-200 p-4">
                        <summary className="cursor-pointer text-sm font-semibold text-ink-700">
                            {t('Translations')}
                        </summary>
                        <div className="mt-4">
                            <TranslationsCard
                                flat
                                languages={languages}
                                value={form.data.translations}
                                onChange={(translations) => form.setData('translations', translations)}
                                fields={fields}
                            />
                        </div>
                    </details>
                )}
                <Checkbox
                    label={t('Published')}
                    checked={form.data.published}
                    onChange={(value) => form.setData('published', value)}
                />
                <div className="flex justify-end gap-2">
                    <Button type="button" variant="secondary" onClick={onClose}>
                        {t('Cancel')}
                    </Button>
                    <Button type="submit" disabled={form.processing}>
                        {t('Save')}
                    </Button>
                </div>
            </form>
        </Modal>
    );
}
