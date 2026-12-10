import { Head, Link } from '@inertiajs/react';

import HelpIcon from '@/components/HelpIcon';
import HelpSearch from '@/components/HelpSearch';
import { StillNeedHelp } from '@/layouts/HelpLayout';
import SiteLayout from '@/layouts/SiteLayout';
import { articleUrl, categoryUrl, type HelpCategory, type HelpListed } from '@/lib/help';
import { useT } from '@/lib/i18n';

export default function Index({ categories, promoted }: { categories: HelpCategory[]; promoted: HelpListed[] }) {
    const t = useT();

    return (
        <SiteLayout>
            <Head title={t('Help centre')}>
                <meta name="description" content={t('Guides and answers about your hosting, domains and account.')} />
            </Head>
            <section className="relative bg-gradient-to-br from-brand-700 via-brand-600 to-brand-500 text-white">
                <div className="mx-auto max-w-3xl px-4 py-20 text-center sm:px-6">
                    <h1 className="text-4xl font-extrabold tracking-tight sm:text-5xl">{t('How can we help?')}</h1>
                    <p className="mt-4 text-lg text-white/80">
                        {t('Guides and answers about your hosting, domains and account.')}
                    </p>
                    <div className="mx-auto mt-8 max-w-2xl text-start">
                        <HelpSearch size="lg" autoFocus />
                    </div>
                </div>
            </section>

            <div className="mx-auto max-w-6xl px-4 py-14 sm:px-6">
                {categories.length === 0 ? (
                    <p className="py-10 text-center text-ink-500">{t('We’re still writing our first articles.')}</p>
                ) : (
                    <div className="grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
                        {categories.map((category) => (
                            <Link
                                key={category.slug}
                                href={categoryUrl(category.slug)}
                                className="group flex gap-4 rounded-2xl border border-slate-200 bg-white p-6 shadow-sm transition hover:-translate-y-0.5 hover:border-brand-300 hover:shadow-md"
                            >
                                <HelpIcon name={category.icon} />
                                <span>
                                    <span className="block font-semibold text-ink-900 group-hover:text-brand-700">
                                        {category.name}
                                    </span>
                                    {category.description && (
                                        <span className="mt-1 block text-sm text-ink-500">{category.description}</span>
                                    )}
                                    <span className="mt-3 block text-xs font-medium text-slate-400">
                                        {category.articles === 1
                                            ? t('1 article')
                                            : t(':count articles', { count: category.articles })}
                                    </span>
                                </span>
                            </Link>
                        ))}
                    </div>
                )}

                {promoted.length > 0 && (
                    <section className="mt-16">
                        <h2 className="text-2xl font-bold tracking-tight">{t('Popular articles')}</h2>
                        <ul className="mt-6 grid gap-x-10 sm:grid-cols-2">
                            {promoted.map((article) => (
                                <li key={article.slug} className="border-b border-slate-100">
                                    <Link href={articleUrl(article.slug)} className="group block py-4">
                                        <span className="block font-medium text-ink-900 group-hover:text-brand-700">
                                            {article.title}
                                        </span>
                                        <span className="mt-1 line-clamp-2 block text-sm text-ink-500">
                                            {article.excerpt}
                                        </span>
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    </section>
                )}
            </div>
            <StillNeedHelp />
        </SiteLayout>
    );
}
