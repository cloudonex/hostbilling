import { Head, Link } from '@inertiajs/react';

import { Highlight } from '@/components/HelpSearch';
import HelpLayout from '@/layouts/HelpLayout';
import { articleUrl, categoryUrl, type HelpListed } from '@/lib/help';
import { useT } from '@/lib/i18n';

export default function Search({ q, results, terms }: { q: string; results: HelpListed[]; terms: string[] }) {
    const t = useT();

    return (
        <HelpLayout crumbs={[{ label: t('Search results') }]} search={q}>
            <Head title={`${t('Search results')} · ${t('Help centre')}`}>
                <meta name="robots" content="noindex" />
            </Head>
            <div className="mx-auto max-w-3xl px-4 py-12 sm:px-6">
                <h1 className="text-2xl font-bold tracking-tight">
                    {q
                        ? results.length === 1
                            ? t('1 result for ":query"', { query: q })
                            : t(':count results for ":query"', { count: results.length, query: q })
                        : t('Search the help centre')}
                </h1>
                {q && results.length === 0 && (
                    <p className="mt-4 text-ink-500">
                        {t('No articles match your search. Try other words.')}{' '}
                        <Link href="/help" className="font-semibold text-brand-600">
                            {t('Browse all topics')}
                        </Link>
                    </p>
                )}
                <ul className="mt-8 divide-y divide-slate-100">
                    {results.map((result) => (
                        <li key={result.slug} className="py-5">
                            <Link
                                href={articleUrl(result.slug)}
                                className="text-lg font-semibold text-ink-900 hover:text-brand-700"
                            >
                                <Highlight text={result.title} terms={terms} />
                            </Link>
                            <p className="mt-1 text-sm text-slate-600">
                                <Highlight text={result.excerpt} terms={terms} />
                            </p>
                            <p className="mt-2 text-xs text-slate-400">
                                <Link href={categoryUrl(result.category_slug)} className="hover:text-brand-600">
                                    {result.category}
                                </Link>{' '}
                                › {result.section}
                            </p>
                        </li>
                    ))}
                </ul>
            </div>
        </HelpLayout>
    );
}
