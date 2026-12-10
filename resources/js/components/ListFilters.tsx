import { router } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import { cx } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { Meta } from '@/types';

export default function ListFilters({
    path,
    meta,
    statuses,
    labels = {},
    search = true,
    extra = {},
}: {
    path: string;
    meta: Meta;
    statuses: string[];
    /** Untranslated labels for statuses whose value doesn't read well, such as `sign_ins`. */
    labels?: Record<string, string>;
    search?: boolean;
    /** Other filters on the page, kept when the status or search changes. */
    extra?: Record<string, string | null | undefined>;
}) {
    const t = useT();
    const [q, setQ] = useState(meta.q ?? '');
    const go = (params: Record<string, string | null>) => {
        const query = Object.fromEntries(
            Object.entries({ ...extra, q: meta.q, status: meta.status, ...params }).filter(([, value]) => value),
        );
        router.get(path, query as Record<string, string>, { preserveState: true });
    };

    function submit(event: FormEvent) {
        event.preventDefault();
        go({ q: q.trim() || null });
    }

    return (
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-100 px-5 py-3">
            <div className="flex flex-wrap gap-1">
                {['', ...statuses].map((status) => (
                    <button
                        key={status || 'all'}
                        type="button"
                        onClick={() => go({ status: status || null })}
                        className={cx(
                            'rounded-full px-3 py-1 text-xs font-semibold',
                            !labels[status] && 'capitalize',
                            (meta.status ?? '') === status
                                ? 'bg-ink-900 text-white'
                                : 'text-ink-500 hover:bg-slate-100',
                        )}
                    >
                        {status ? t(labels[status] ?? status.replace(/_/g, ' ')) : t('All')}
                    </button>
                ))}
            </div>
            {search && (
                <form onSubmit={submit}>
                    <input
                        value={q}
                        onChange={(event) => setQ(event.target.value)}
                        placeholder={t('Search…')}
                        className="h-9 w-56 rounded-lg border border-slate-300 px-3 text-sm focus:border-brand-500 focus:outline-none"
                    />
                </form>
            )}
        </div>
    );
}
