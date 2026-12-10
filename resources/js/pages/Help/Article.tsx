import { Head, Link, router } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import { cx } from '@/components/ui';
import HelpLayout from '@/layouts/HelpLayout';
import { formatDate } from '@/lib/format';
import { articleUrl, categoryUrl, type HelpLink } from '@/lib/help';
import { useT } from '@/lib/i18n';

type Article = {
    slug: string;
    title: string;
    body: string;
    published: boolean;
    clients_only: boolean;
    helpful: number;
    not_helpful: number;
    updated_at: string;
};

type Trail = { section: string; category: string; category_slug: string };

/** Gives each `<h2>` an id so the contents can link to it. Works on the server-rendered HTML string. */
function withAnchors(html: string) {
    const headings: { id: string; text: string }[] = [];
    const body = html.replace(/<h2>([\s\S]*?)<\/h2>/g, (_, inner: string) => {
        const text = inner
            .replace(/<[^>]+>/g, '')
            .replace(/&amp;/g, '&')
            .trim();
        const base =
            text
                .toLowerCase()
                .replace(/[^\p{L}\p{N}]+/gu, '-')
                .replace(/^-|-$/g, '') || 'section';
        let id = base;
        for (let n = 2; headings.some((heading) => heading.id === id); n++) id = `${base}-${n}`;
        headings.push({ id, text });
        return `<h2 id="${id}">${inner}</h2>`;
    });

    return { body, headings };
}

export default function ArticlePage({
    article,
    trail,
    related,
    vote,
    summary,
}: {
    article: Article;
    trail: Trail;
    related: HelpLink[];
    vote: boolean | null;
    summary: string;
}) {
    const t = useT();
    const { body, headings } = useMemo(() => withAnchors(article.body), [article.body]);
    const [sending, setSending] = useState(false);
    const votes = article.helpful + article.not_helpful;

    function send(helpful: boolean) {
        setSending(true);
        router.post(
            `${articleUrl(article.slug)}/votes`,
            { helpful },
            { preserveScroll: true, onFinish: () => setSending(false) },
        );
    }

    return (
        <HelpLayout
            crumbs={[{ label: trail.category, href: categoryUrl(trail.category_slug) }, { label: trail.section }]}
        >
            <Head title={`${article.title} · ${t('Help centre')}`}>
                {summary && <meta name="description" content={summary} />}
                <meta property="og:title" content={article.title} />
            </Head>
            <div className="mx-auto grid max-w-6xl gap-12 px-4 py-12 sm:px-6 lg:grid-cols-[1fr_16rem]">
                <article className="min-w-0">
                    {!article.published && (
                        <p className="mb-4 rounded-lg bg-amber-50 px-3 py-2 text-sm font-medium text-amber-800 ring-1 ring-amber-200">
                            {t('Draft preview. Only staff can see this article.')}
                        </p>
                    )}
                    <h1 className="text-3xl font-extrabold tracking-tight sm:text-4xl">{article.title}</h1>
                    <p className="mt-3 flex flex-wrap items-center gap-2 text-sm text-ink-500">
                        {t('Updated :date', { date: formatDate(article.updated_at) })}
                        {article.clients_only && (
                            <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-600">
                                {t('For clients')}
                            </span>
                        )}
                    </p>
                    <div className="rich-text mt-8" dangerouslySetInnerHTML={{ __html: body }} />

                    <section
                        aria-labelledby="helpful"
                        className="mt-12 rounded-2xl border border-slate-200 bg-slate-50/70 p-6 text-center"
                    >
                        <h2 id="helpful" className="font-semibold">
                            {vote === null ? t('Was this article helpful?') : t('Thanks for your feedback!')}
                        </h2>
                        <div className="mt-4 flex justify-center gap-3">
                            {[
                                { value: true, label: t('Yes') },
                                { value: false, label: t('No') },
                            ].map((option) => (
                                <button
                                    key={String(option.value)}
                                    type="button"
                                    disabled={sending || !article.published}
                                    aria-pressed={vote === option.value}
                                    onClick={() => send(option.value)}
                                    className={cx(
                                        'min-w-24 rounded-lg border px-4 py-2 text-sm font-semibold transition disabled:opacity-60',
                                        vote === option.value
                                            ? 'border-brand-600 bg-brand-600 text-white'
                                            : 'border-slate-300 bg-white text-ink-700 hover:border-brand-400',
                                    )}
                                >
                                    {option.label}
                                </button>
                            ))}
                        </div>
                        {votes > 0 && (
                            <p className="mt-3 text-xs text-ink-500">
                                {t(':helpful out of :total found this helpful', {
                                    helpful: article.helpful,
                                    total: votes,
                                })}
                            </p>
                        )}
                        {vote === false && (
                            <p className="mt-3 text-sm text-slate-600">
                                {t('Sorry about that.')}{' '}
                                <Link href="/client/tickets/create" className="font-semibold text-brand-600">
                                    {t('Ask our team')}
                                </Link>
                            </p>
                        )}
                    </section>
                </article>

                <aside className="space-y-8 lg:sticky lg:top-24 lg:self-start">
                    {headings.length > 1 && (
                        <nav aria-labelledby="contents">
                            <h2 id="contents" className="text-xs font-semibold tracking-wide text-slate-400 uppercase">
                                {t('On this page')}
                            </h2>
                            <ul className="mt-3 space-y-1 border-s border-slate-200">
                                {headings.map((heading) => (
                                    <li key={heading.id}>
                                        <a
                                            href={`#${heading.id}`}
                                            className="-ms-px block border-s-2 border-transparent ps-3 py-1 text-sm text-slate-600 hover:border-brand-500 hover:text-brand-700"
                                        >
                                            {heading.text}
                                        </a>
                                    </li>
                                ))}
                            </ul>
                        </nav>
                    )}
                    {related.length > 0 && (
                        <nav aria-labelledby="related">
                            <h2 id="related" className="text-xs font-semibold tracking-wide text-slate-400 uppercase">
                                {t('In this section')}
                            </h2>
                            <ul className="mt-3 space-y-1">
                                {related.map((link) => (
                                    <li key={link.slug}>
                                        <Link
                                            href={articleUrl(link.slug)}
                                            className="block rounded-lg px-3 py-1.5 text-sm text-slate-600 hover:bg-slate-50 hover:text-brand-700"
                                        >
                                            {link.title}
                                        </Link>
                                    </li>
                                ))}
                            </ul>
                        </nav>
                    )}
                </aside>
            </div>
        </HelpLayout>
    );
}
