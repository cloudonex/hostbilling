import { useEffect, useState } from 'react';

/** An article in a list, search result or suggestion. */
export type HelpListed = {
    slug: string;
    title: string;
    excerpt: string;
    section: string;
    category: string;
    category_slug: string;
};

export type HelpLink = { slug: string; title: string };

export type HelpCategory = {
    slug: string;
    name: string;
    description: string | null;
    icon: string;
    articles: number;
};

export const articleUrl = (slug: string) => `/help/articles/${slug}`;
export const categoryUrl = (slug: string) => `/help/categories/${slug}`;

/** Articles matching what someone is typing, fetched once they pause. */
export function useHelpSuggestions(query: string, minimum = 3) {
    const [results, setResults] = useState<HelpListed[]>([]);
    const [loading, setLoading] = useState(false);
    const text = query.trim();

    useEffect(() => {
        if (text.length < minimum) {
            setResults([]);
            return;
        }
        const controller = new AbortController();
        const timer = window.setTimeout(() => {
            setLoading(true);
            fetch(`/help/suggestions?q=${encodeURIComponent(text)}`, {
                headers: { Accept: 'application/json' },
                signal: controller.signal,
            })
                .then((response) => (response.ok ? response.json() : []))
                .then((found: HelpListed[]) => setResults(found))
                .catch(() => {})
                .finally(() => setLoading(false));
        }, 250);

        return () => {
            window.clearTimeout(timer);
            controller.abort();
        };
    }, [text, minimum]);

    return { results, loading };
}

/** Splits text so searched words can be marked. */
export function highlightParts(text: string, terms: string[]): { text: string; match: boolean }[] {
    const words = terms.filter((term) => term.length > 0);
    if (words.length === 0) return [{ text, match: false }];
    const escaped = words.map((word) => word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
    const pattern = new RegExp(`(${escaped.join('|')})`, 'giu');

    return text
        .split(pattern)
        .filter((part) => part !== '')
        .map((part) => ({ text: part, match: words.some((word) => word.toLowerCase() === part.toLowerCase()) }));
}
