import { Head, router, useForm } from '@inertiajs/react';
import { type DragEvent, type FormEvent, useEffect, useRef, useState } from 'react';

import CopyField from '@/components/CopyField';
import { Thumb } from '@/components/MediaPicker';
import { Button, Card, Checkbox, cx, Empty, Field, Input, Modal, PageHeader, Pagination } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDateTime } from '@/lib/format';
import { tk, translate, useT } from '@/lib/i18n';
import { fetchUsage, formatBytes, isImage, uploadFile } from '@/lib/upload';
import type { Media, Meta } from '@/types';

type Props = {
    items: Media[];
    meta: Meta & { kind: string | null };
    storage: { media_disk: string; downloads_disk: string; max_megabytes: number };
};

const KINDS = [
    ['', tk('All')],
    ['images', tk('Images')],
    ['files', tk('Files')],
    ['private', tk('Private downloads')],
] as const;

function diskLabel(disk: string): string {
    if (disk === 'public' || disk === 'local') return translate('this server');
    return translate(':disk bucket', { disk });
}

export default function MediaPage({ items, meta, storage }: Props) {
    const t = useT();
    const [q, setQ] = useState(meta.q ?? '');
    const [privateUpload, setPrivateUpload] = useState(meta.kind === 'private');
    const [uploading, setUploading] = useState(0);
    const [errors, setErrors] = useState<string[]>([]);
    const [dragging, setDragging] = useState(false);
    const [selected, setSelected] = useState<Media | null>(null);
    const input = useRef<HTMLInputElement>(null);

    const go = (params: Record<string, string | null>) => {
        const query = Object.fromEntries(
            Object.entries({ q: meta.q, kind: meta.kind, ...params }).filter(([, value]) => value),
        );
        router.get('/admin/media', query as Record<string, string>, { preserveState: true });
    };

    async function upload(files: FileList | File[]) {
        const list = Array.from(files);
        const failed: string[] = [];
        setErrors([]);
        setUploading(list.length);
        for (const file of list) {
            try {
                await uploadFile(file, { private: privateUpload });
            } catch (failure) {
                failed.push((failure as Error).message);
            }
            setUploading((count) => count - 1);
        }
        setErrors(failed);
        router.reload({ only: ['items', 'meta'] });
    }

    function drop(event: DragEvent) {
        event.preventDefault();
        setDragging(false);
        if (event.dataTransfer.files.length) void upload(event.dataTransfer.files);
    }

    function search(event: FormEvent) {
        event.preventDefault();
        go({ q: q.trim() || null, page: null });
    }

    return (
        <AdminLayout>
            <Head title={t('Media')} />
            <PageHeader
                title={t('Media library')}
                description={t(
                    'Website files are stored on :media, private downloads on :downloads. Up to :size MB per file.',
                    {
                        media: diskLabel(storage.media_disk),
                        downloads: diskLabel(storage.downloads_disk),
                        size: storage.max_megabytes,
                    },
                )}
            />

            <div
                onDragOver={(event) => {
                    event.preventDefault();
                    setDragging(true);
                }}
                onDragLeave={() => setDragging(false)}
                onDrop={drop}
                className={cx(
                    'mb-6 flex flex-wrap items-center justify-between gap-4 rounded-2xl border-2 border-dashed bg-white px-6 py-5 transition',
                    dragging ? 'border-brand-500 bg-brand-50/50' : 'border-slate-200',
                )}
            >
                <div>
                    <p className="font-semibold">
                        {uploading > 0
                            ? uploading > 1
                                ? t('Uploading :count files…', { count: uploading })
                                : t('Uploading 1 file…')
                            : t('Drop files here')}
                    </p>
                    <p className="text-sm text-ink-500">
                        {t(
                            'Images, PDFs, video, audio and ZIPs can be published. Anything can be stored privately for customers to download after buying.',
                        )}
                    </p>
                </div>
                <div className="flex items-center gap-4">
                    <Checkbox
                        label={t('Private download')}
                        checked={privateUpload}
                        onChange={(value) => setPrivateUpload(value)}
                    />
                    <Button type="button" onClick={() => input.current?.click()} disabled={uploading > 0}>
                        {t('Upload files')}
                    </Button>
                    <input
                        ref={input}
                        type="file"
                        multiple
                        className="hidden"
                        onChange={(event) => {
                            if (event.target.files?.length) void upload(event.target.files);
                            event.target.value = '';
                        }}
                    />
                </div>
            </div>
            {errors.length > 0 && (
                <div className="mb-6 rounded-2xl border border-rose-200 bg-rose-50 px-5 py-4 text-sm text-rose-900">
                    {errors.map((message) => (
                        <p key={message}>{t.message(message)}</p>
                    ))}
                </div>
            )}

            <Card>
                <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-100 px-5 py-3">
                    <div className="flex flex-wrap gap-1">
                        {KINDS.map(([value, label]) => (
                            <button
                                key={value || 'all'}
                                type="button"
                                onClick={() => go({ kind: value || null, page: null })}
                                className={cx(
                                    'rounded-full px-3 py-1 text-xs font-semibold',
                                    (meta.kind ?? '') === value
                                        ? 'bg-ink-900 text-white'
                                        : 'text-ink-500 hover:bg-slate-100',
                                )}
                            >
                                {t(label)}
                            </button>
                        ))}
                    </div>
                    <form onSubmit={search}>
                        <input
                            value={q}
                            onChange={(event) => setQ(event.target.value)}
                            placeholder={t('Search by name or alt text…')}
                            className="h-9 w-64 rounded-lg border border-slate-300 px-3 text-sm focus:border-brand-500 focus:outline-none"
                        />
                    </form>
                </div>
                {items.length === 0 ? (
                    <Empty
                        title={t('No files yet')}
                        description={t('Upload images and files to use them across the site.')}
                    />
                ) : (
                    <div className="grid grid-cols-2 gap-4 p-5 sm:grid-cols-4 lg:grid-cols-6">
                        {items.map((media) => (
                            <button
                                key={media.id}
                                type="button"
                                onClick={() => setSelected(media)}
                                className="overflow-hidden rounded-xl border border-slate-200 text-start transition hover:border-brand-500 hover:shadow-md"
                            >
                                <Thumb media={media} />
                                <p className="truncate px-2.5 pt-2 text-xs font-medium">{media.name}</p>
                                <p className="px-2.5 pb-2 text-[11px] text-ink-500">
                                    {formatBytes(media.size)}
                                    {media.private && ` · ${t('private')}`}
                                </p>
                            </button>
                        ))}
                    </div>
                )}
                <Pagination meta={meta} path="/admin/media" extra={{ kind: meta.kind }} />
            </Card>

            <Modal open={Boolean(selected)} onClose={() => setSelected(null)} title={t('File details')} wide>
                {selected && <Details key={selected.id} media={selected} onDone={() => setSelected(null)} />}
            </Modal>
        </AdminLayout>
    );
}

function Details({ media, onDone }: { media: Media; onDone: () => void }) {
    const t = useT();
    const [used, setUsed] = useState<string[] | null>(null);
    const form = useForm({ name: media.name, alt: media.alt ?? '' });

    useEffect(() => {
        void fetchUsage(media.uuid).then(setUsed);
    }, [media.id]);

    function save(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, alt: data.alt || null }));
        form.put(`/admin/media/${media.uuid}`, { preserveScroll: true, onSuccess: onDone });
    }

    function destroy() {
        const warning = used?.length ? `\n\n${t('It is still used: :places.', { places: used.join(', ') })}` : '';
        if (!confirm(t('Delete :name? This removes the file for good.', { name: media.name }) + warning)) return;
        router.delete(`/admin/media/${media.uuid}${used?.length ? '?force=true' : ''}`, {
            preserveScroll: true,
            onSuccess: onDone,
        });
    }

    return (
        <div className="grid gap-6 sm:grid-cols-[220px_1fr]">
            <div>
                <Thumb media={media} className="rounded-xl ring-1 ring-slate-200" />
                {isImage(media) && media.url && (
                    <a
                        href={media.url}
                        target="_blank"
                        rel="noreferrer"
                        className="mt-2 block text-center text-xs font-semibold text-brand-600"
                    >
                        {t('Open full size')}
                    </a>
                )}
            </div>
            <form onSubmit={save} className="space-y-4">
                <Field label={t('Name')} error={form.errors.name}>
                    <Input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} />
                </Field>
                {isImage(media) && (
                    <Field label={t('Alt text')} hint={t('Describes the image for screen readers and search engines.')}>
                        <Input value={form.data.alt} onChange={(e) => form.setData('alt', e.target.value)} />
                    </Field>
                )}
                {media.url ? (
                    <CopyField label={t('Public URL')} value={media.url} />
                ) : (
                    <p className="rounded-lg bg-amber-50 px-3 py-2 text-xs text-amber-800">
                        {t(
                            'Private file: attach it to a product as its download. Customers get a signed link after paying.',
                        )}
                    </p>
                )}
                <dl className="grid grid-cols-2 gap-2 text-xs text-ink-500">
                    <dt>{t('Type')}</dt>
                    <dd className="text-ink-900">{media.mime ?? t('Unknown')}</dd>
                    <dt>{t('Size')}</dt>
                    <dd className="text-ink-900">{formatBytes(media.size)}</dd>
                    <dt>{t('Stored on')}</dt>
                    <dd className="text-ink-900">{diskLabel(media.disk)}</dd>
                    <dt>{t('Uploaded')}</dt>
                    <dd className="text-ink-900">{formatDateTime(media.created_at)}</dd>
                    <dt>{t('Used in')}</dt>
                    <dd className="text-ink-900">
                        {used === null ? t('Checking…') : used.length ? used.join(', ') : t('Not used anywhere')}
                    </dd>
                </dl>
                <div className="flex justify-between gap-2 border-t border-slate-100 pt-4">
                    <Button type="button" variant="danger" onClick={destroy}>
                        {t('Delete')}
                    </Button>
                    <Button type="submit" disabled={form.processing}>
                        {t('Save')}
                    </Button>
                </div>
            </form>
        </div>
    );
}
