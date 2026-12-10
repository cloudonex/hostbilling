import { Link, router } from '@inertiajs/react';
import { type FormEvent, type KeyboardEvent, type ReactNode, useId, useState } from 'react';

import { cx } from '@/components/ui';
import { articleUrl, highlightParts, useHelpSuggestions } from '@/lib/help';
import { useT } from '@/lib/i18n';

/** Marks the searched words in a piece of text. */
export function Highlight({ text, terms }: { text: string; terms: string[] }): ReactNode {
    return highlightParts(text, terms).map((part, index) =>
        part.match ? (
            <mark key={index} className="rounded bg-amber-100 px-0.5 text-inherit">
                {part.text}
            </mark>
        ) : (
            part.text
        ),
    );
}

/** The help centre's search box: suggests articles while typing and opens the results page on Enter. */
export default function HelpSearch({
    initial = '',
    size = 'md',
    autoFocus = false,
}: {
    initial?: string;
    size?: 'md' | 'lg';
    autoFocus?: boolean;
}) {
    const t = useT();
    const id = useId();
    const [query, setQuery] = useState(initial);
    const [open, setOpen] = useState(false);
    const [active, setActive] = useState(-1);
    const { results } = useHelpSuggestions(query, 2);
    const terms = query.toLowerCase().split(/[^\p{L}\p{N}]+/u);
    const showing = open && results.length > 0;

    function submit(event: FormEvent) {
        event.preventDefault();
        const chosen = results[active];
        if (showing && chosen) {
            router.visit(articleUrl(chosen.slug));
            return;
        }
        if (query.trim()) router.get('/help/search', { q: query.trim() });
    }

    function keys(event: KeyboardEvent) {
        if (!showing) return;
        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            const last = results.length - 1;
            setActive((current) =>
                event.key === 'ArrowDown' ? (current >= last ? -1 : current + 1) : current < 0 ? last : current - 1,
            );
        } else if (event.key === 'Escape') {
            setOpen(false);
        }
    }

    return (
        <form onSubmit={submit} role="search" className="relative">
            <label htmlFor={id} className="sr-only">
                {t('Search the help centre')}
            </label>
            <svg
                viewBox="0 0 24 24"
                className={cx(
                    'pointer-events-none absolute start-4 top-1/2 z-10 -translate-y-1/2 text-slate-400',
                    size === 'lg' ? 'size-6' : 'size-5',
                )}
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                aria-hidden
            >
                <circle cx="11" cy="11" r="7" />
                <path d="m20 20-3.5-3.5" strokeLinecap="round" />
            </svg>
            <input
                id={id}
                type="search"
                value={query}
                autoFocus={autoFocus}
                autoComplete="off"
                role="combobox"
                aria-expanded={showing}
                aria-controls={`${id}-list`}
                aria-activedescendant={active >= 0 ? `${id}-${active}` : undefined}
                placeholder={t('Search for answers…')}
                onChange={(event) => {
                    setQuery(event.target.value);
                    setOpen(true);
                    setActive(-1);
                }}
                onFocus={() => setOpen(true)}
                onBlur={() => window.setTimeout(() => setOpen(false), 150)}
                onKeyDown={keys}
                className={cx(
                    'w-full rounded-xl border border-slate-200 bg-white text-ink-900 shadow-sm outline-none placeholder:text-slate-400 focus:border-brand-500 focus:ring-4 focus:ring-brand-500/15',
                    size === 'lg' ? 'h-14 ps-13 pe-4 text-lg' : 'h-11 ps-11 pe-4',
                )}
            />
            {showing && (
                <ul
                    id={`${id}-list`}
                    role="listbox"
                    className="absolute inset-x-0 top-full z-30 mt-2 overflow-hidden rounded-xl border border-slate-200 bg-white text-start shadow-xl"
                >
                    {results.map((result, index) => (
                        <li key={result.slug} id={`${id}-${index}`} role="option" aria-selected={index === active}>
                            <Link
                                href={articleUrl(result.slug)}
                                className={cx('block px-4 py-3 hover:bg-slate-50', index === active && 'bg-slate-50')}
                            >
                                <span className="block font-medium text-ink-900">
                                    <Highlight text={result.title} terms={terms} />
                                </span>
                                <span className="block text-xs text-ink-500">
                                    {result.category} › {result.section}
                                </span>
                            </Link>
                        </li>
                    ))}
                    <li className="border-t border-slate-100">
                        <Link
                            href={`/help/search?q=${encodeURIComponent(query.trim())}`}
                            className="block px-4 py-2.5 text-sm font-semibold text-brand-600 hover:bg-slate-50"
                        >
                            {t('See all results for ":query"', { query: query.trim() })}
                        </Link>
                    </li>
                </ul>
            )}
        </form>
    );
}
