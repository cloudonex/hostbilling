import { type DragEvent, type FormEvent, useCallback, useEffect, useRef, useState } from 'react';

import { Button, cx, Modal } from '@/components/ui';
import { tk, useT } from '@/lib/i18n';
import { fetchLibrary, formatBytes, isImage, uploadFile } from '@/lib/upload';
import type { Media } from '@/types';

type Kind = 'images' | 'files' | 'private';

const LABELS: Record<Kind, string> = {
    images: tk('Images'),
    files: tk('Files'),
    private: tk('Private downloads'),
};

/** Choose a file from the media library, or upload a new one into it. */
export default function MediaPicker({
    open,
    onClose,
    onSelect,
    kinds = ['images'],
    title,
}: {
    open: boolean;
    onClose: () => void;
    onSelect: (media: Media) => void;
    kinds?: Kind[];
    title?: string;
}) {
    const t = useT();

    return (
        <Modal open={open} onClose={onClose} title={title ?? t('Choose from the media library')} huge>
            {open && (
                <Library
                    kinds={kinds}
                    onSelect={(media) => {
                        onSelect(media);
                        onClose();
                    }}
                />
            )}
        </Modal>
    );
}

function Library({ kinds, onSelect }: { kinds: Kind[]; onSelect: (media: Media) => void }) {
    const t = useT();
    const [kind, setKind] = useState<Kind>(kinds[0]);
    const [q, setQ] = useState('');
    const [query, setQuery] = useState('');
    const [items, setItems] = useState<Media[]>([]);
    const [page, setPage] = useState(1);
    const [hasMore, setHasMore] = useState(false);
    const [loading, setLoading] = useState(true);
    const [uploading, setUploading] = useState(0);
    const [error, setError] = useState<string | null>(null);
    const [dragging, setDragging] = useState(false);
    const input = useRef<HTMLInputElement>(null);

    const load = useCallback(
        async (next: number) => {
            setLoading(true);
            try {
                const result = await fetchLibrary({ q: query, kind, page: next });
                setItems((current) => (next === 1 ? result.items : [...current, ...result.items]));
                setHasMore(result.has_more);
                setPage(next);
            } catch (failure) {
                setError((failure as Error).message);
            } finally {
                setLoading(false);
            }
        },
        [query, kind],
    );

    useEffect(() => {
        void load(1);
    }, [load]);

    async function upload(files: FileList | File[]) {
        setError(null);
        const list = Array.from(files);
        setUploading(list.length);
        const added: Media[] = [];
        for (const file of list) {
            try {
                added.push(await uploadFile(file, { private: kind === 'private' }));
            } catch (failure) {
                setError((failure as Error).message);
            }
            setUploading((count) => count - 1);
        }
        setItems((current) => [...added.reverse(), ...current]);
        if (added.length === 1) onSelect(added[0]);
    }

    function drop(event: DragEvent) {
        event.preventDefault();
        setDragging(false);
        if (event.dataTransfer.files.length) void upload(event.dataTransfer.files);
    }

    function search(event: FormEvent) {
        event.preventDefault();
        setQuery(q.trim());
    }

    return (
        <div
            onDragOver={(event) => {
                event.preventDefault();
                setDragging(true);
            }}
            onDragLeave={() => setDragging(false)}
            onDrop={drop}
            className={cx('relative', dragging && 'rounded-xl ring-2 ring-brand-500 ring-offset-4')}
        >
            <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                <div className="flex gap-1">
                    {kinds.length > 1 &&
                        kinds.map((value) => (
                            <button
                                key={value}
                                type="button"
                                onClick={() => setKind(value)}
                                className={cx(
                                    'rounded-full px-3 py-1 text-xs font-semibold',
                                    kind === value ? 'bg-ink-900 text-white' : 'text-ink-500 hover:bg-slate-100',
                                )}
                            >
                                {t(LABELS[value])}
                            </button>
                        ))}
                </div>
                <div className="flex items-center gap-2">
                    <form onSubmit={search}>
                        <input
                            value={q}
                            onChange={(event) => setQ(event.target.value)}
                            placeholder={t('Search…')}
                            className="h-9 w-48 rounded-lg border border-slate-300 px-3 text-sm focus:border-brand-500 focus:outline-none"
                        />
                    </form>
                    <Button type="button" size="sm" onClick={() => input.current?.click()} disabled={uploading > 0}>
                        {uploading > 0 ? t('Uploading :count…', { count: uploading }) : t('Upload')}
                    </Button>
                    <input
                        ref={input}
                        type="file"
                        multiple
                        className="hidden"
                        accept={kind === 'images' ? 'image/png,image/jpeg,image/gif,image/webp' : undefined}
                        onChange={(event) => {
                            if (event.target.files?.length) void upload(event.target.files);
                            event.target.value = '';
                        }}
                    />
                </div>
            </div>

            {kind === 'private' && (
                <p className="mb-4 rounded-lg bg-amber-50 px-3 py-2 text-xs text-amber-800">
                    {t('Private files are never published. Customers get them through a signed download after paying.')}
                </p>
            )}
            {error && <p className="mb-4 rounded-lg bg-rose-50 px-3 py-2 text-sm text-rose-700">{t.message(error)}</p>}

            {items.length === 0 && !loading ? (
                <div className="rounded-xl border-2 border-dashed border-slate-200 py-16 text-center text-sm text-ink-500">
                    {t('Nothing here yet. Drop files here or use Upload.')}
                </div>
            ) : (
                <div className="grid max-h-[60vh] grid-cols-2 gap-3 overflow-y-auto sm:grid-cols-4 lg:grid-cols-6">
                    {items.map((media) => (
                        <button
                            key={media.id}
                            type="button"
                            onClick={() => onSelect(media)}
                            className="group overflow-hidden rounded-xl border border-slate-200 text-start transition hover:border-brand-500 hover:ring-2 hover:ring-brand-500/30"
                        >
                            <Thumb media={media} />
                            <p className="truncate px-2 pt-1.5 text-xs font-medium">{media.name}</p>
                            <p className="px-2 pb-1.5 text-[11px] text-ink-500">{formatBytes(media.size)}</p>
                        </button>
                    ))}
                </div>
            )}
            {hasMore && (
                <div className="mt-4 text-center">
                    <Button variant="secondary" size="sm" disabled={loading} onClick={() => void load(page + 1)}>
                        {t('Load more')}
                    </Button>
                </div>
            )}
            {loading && items.length === 0 && <p className="py-10 text-center text-sm text-ink-500">{t('Loading…')}</p>}
        </div>
    );
}

export function Thumb({ media, className }: { media: Media; className?: string }) {
    const t = useT();
    if (isImage(media) && media.url) {
        return (
            <div className={cx('aspect-square bg-slate-100', className)}>
                <img src={media.url} alt={media.alt ?? ''} loading="lazy" className="size-full object-cover" />
            </div>
        );
    }

    const extension = media.name.includes('.') ? media.name.split('.').pop()?.slice(0, 5).toUpperCase() : 'FILE';

    return (
        <div className={cx('grid aspect-square place-items-center bg-slate-50', className)}>
            <span className="flex flex-col items-center gap-1">
                <span className="rounded-md bg-white px-2 py-1 font-mono text-xs font-bold text-ink-700 ring-1 ring-slate-200">
                    {extension}
                </span>
                {media.private && <span className="text-[10px] font-semibold text-amber-700">{t('Private')}</span>}
            </span>
        </div>
    );
}
