import { router } from '@inertiajs/react';
import { type KeyboardEvent, useEffect, useId, useMemo, useRef, useState } from 'react';

import { cx, StatusBadge } from '@/components/ui';
import { useMoney } from '@/lib/format';
import { tk, useT } from '@/lib/i18n';

type Hit = { title: string; subtitle: string | null; status: string | null; total: number | null; url: string };
type Group = { kind: string; results: Hit[] };
export type SearchPage = { label: string; href: string };

const KINDS: Record<string, string> = {
    pages: tk('Go to'),
    clients: tk('Clients'),
    invoices: tk('Invoices'),
    quotes: tk('Quotes'),
    orders: tk('Orders'),
    services: tk('Services'),
    domains: tk('Domains'),
    tickets: tk('Tickets'),
    articles: tk('Help articles'),
};

/** Searches everything staff may open, plus the admin's own pages. Opens with ⌘K, Ctrl+K or "/". */
export default function AdminSearch({ pages }: { pages: SearchPage[] }) {
    const t = useT();
    const money = useMoney();
    const id = useId();
    const input = useRef<HTMLInputElement>(null);
    const [query, setQuery] = useState('');
    const [open, setOpen] = useState(false);
    const [groups, setGroups] = useState<Group[]>([]);
    const [loading, setLoading] = useState(false);
    const [active, setActive] = useState(0);
    const text = query.trim();
    const mac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);

    useEffect(() => {
        function shortcut(event: globalThis.KeyboardEvent) {
            const typing =
                event.target instanceof HTMLElement &&
                event.target.closest('input, textarea, select, [contenteditable]');
            if (
                ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') ||
                (event.key === '/' && !typing)
            ) {
                event.preventDefault();
                input.current?.focus();
                input.current?.select();
            }
        }
        window.addEventListener('keydown', shortcut);
        return () => window.removeEventListener('keydown', shortcut);
    }, []);

    useEffect(() => {
        if (text.length < 2) {
            setGroups([]);
            return;
        }
        const controller = new AbortController();
        const timer = window.setTimeout(() => {
            setLoading(true);
            fetch(`/admin/search?q=${encodeURIComponent(text)}`, {
                headers: { Accept: 'application/json' },
                signal: controller.signal,
            })
                .then((response) => (response.ok ? response.json() : []))
                .then((found: Group[]) => {
                    setGroups(found);
                    setActive(0);
                })
                .catch(() => {})
                .finally(() => setLoading(false));
        }, 200);

        return () => {
            window.clearTimeout(timer);
            controller.abort();
        };
    }, [text]);

    const all = useMemo(() => {
        const lower = text.toLowerCase();
        const matching = lower
            ? pages
                  .filter((page) => t(page.label).toLowerCase().includes(lower))
                  .slice(0, 4)
                  .map((page) => ({ title: t(page.label), subtitle: null, status: null, total: null, url: page.href }))
            : [];
        return [...(matching.length ? [{ kind: 'pages', results: matching }] : []), ...groups];
    }, [groups, pages, text, t]);
    const flat = all.flatMap((group) => group.results);
    const showing = open && text.length > 0;

    function go(hit: Hit | undefined) {
        if (!hit) return;
        setOpen(false);
        setQuery('');
        input.current?.blur();
        router.visit(hit.url);
    }

    function keys(event: KeyboardEvent<HTMLInputElement>) {
        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            if (flat.length === 0) return;
            setActive((current) =>
                event.key === 'ArrowDown' ? (current + 1) % flat.length : (current - 1 + flat.length) % flat.length,
            );
        } else if (event.key === 'Enter') {
            event.preventDefault();
            go(flat[active]);
        } else if (event.key === 'Escape') {
            setOpen(false);
            input.current?.blur();
        }
    }

    let index = -1;

    return (
        <div className="relative w-full max-w-xl">
            <svg
                viewBox="0 0 24 24"
                className="pointer-events-none absolute start-3 top-1/2 z-10 size-4 -translate-y-1/2 text-slate-400"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                aria-hidden
            >
                <circle cx="11" cy="11" r="7" />
                <path d="m20 20-3.5-3.5" strokeLinecap="round" />
            </svg>
            <input
                ref={input}
                type="search"
                role="combobox"
                aria-label={t('Search')}
                aria-expanded={showing}
                aria-controls={`${id}-results`}
                aria-activedescendant={showing && flat.length ? `${id}-${active}` : undefined}
                autoComplete="off"
                value={query}
                placeholder={t('Search clients, invoices, domains…')}
                onChange={(event) => {
                    setQuery(event.target.value);
                    setOpen(true);
                    setActive(0);
                }}
                onFocus={() => setOpen(true)}
                onBlur={() => window.setTimeout(() => setOpen(false), 150)}
                onKeyDown={keys}
                className="h-10 w-full rounded-lg border border-slate-200 bg-slate-50 ps-9 pe-3 text-sm text-ink-900 outline-none placeholder:text-slate-400 focus:border-brand-500 focus:bg-white focus:ring-4 focus:ring-brand-500/15"
            />
            {!query && (
                <kbd className="pointer-events-none absolute end-3 top-1/2 hidden -translate-y-1/2 rounded border border-slate-200 bg-white px-1.5 py-0.5 font-sans text-[11px] text-slate-400 sm:block">
                    {mac ? '⌘K' : 'Ctrl K'}
                </kbd>
            )}
            {showing && (
                <div
                    id={`${id}-results`}
                    role="listbox"
                    className="absolute inset-x-0 top-full z-40 mt-2 max-h-[70vh] overflow-y-auto rounded-xl border border-slate-200 bg-white py-2 shadow-xl"
                >
                    {all.length === 0 ? (
                        <p className="px-4 py-6 text-center text-sm text-ink-500">
                            {text.length < 2 || loading
                                ? t('Searching…')
                                : t('Nothing matches ":query".', { query: text })}
                        </p>
                    ) : (
                        all.map((group) => (
                            <div key={group.kind} role="group" aria-label={t(KINDS[group.kind] ?? group.kind)}>
                                <p className="px-4 pt-2 pb-1 text-[11px] font-semibold tracking-wider text-slate-400 uppercase">
                                    {t(KINDS[group.kind] ?? group.kind)}
                                </p>
                                {group.results.map((hit) => {
                                    index += 1;
                                    const position = index;
                                    return (
                                        <a
                                            key={hit.url}
                                            id={`${id}-${position}`}
                                            role="option"
                                            aria-selected={position === active}
                                            href={hit.url}
                                            onMouseEnter={() => setActive(position)}
                                            onMouseDown={(event) => event.preventDefault()}
                                            onClick={(event) => {
                                                event.preventDefault();
                                                go(hit);
                                            }}
                                            className={cx(
                                                'flex items-center gap-3 px-4 py-2 text-sm',
                                                position === active && 'bg-brand-50',
                                            )}
                                        >
                                            <span className="min-w-0 flex-1">
                                                <span className="block truncate font-medium text-ink-900">
                                                    {hit.title}
                                                </span>
                                                {hit.subtitle && (
                                                    <span className="block truncate text-xs text-ink-500">
                                                        {hit.subtitle}
                                                    </span>
                                                )}
                                            </span>
                                            {hit.total !== null && (
                                                <span className="text-xs text-ink-500 tabular-nums">
                                                    {money(hit.total)}
                                                </span>
                                            )}
                                            {hit.status && <StatusBadge status={hit.status} />}
                                        </a>
                                    );
                                })}
                            </div>
                        ))
                    )}
                </div>
            )}
        </div>
    );
}
