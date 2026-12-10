import { Head, Link } from '@inertiajs/react';

import HelpIcon from '@/components/HelpIcon';
import { cx } from '@/components/ui';
import HelpLayout from '@/layouts/HelpLayout';
import { articleUrl, categoryUrl, type HelpCategory, type HelpLink } from '@/lib/help';
import { useT } from '@/lib/i18n';

type Section = { name: string; articles: HelpLink[] };

export default function Category({
    category,
    sections,
    categories,
}: {
    category: HelpCategory;
    sections: Section[];
    categories: HelpCategory[];
}) {
    const t = useT();

    return (
        <HelpLayout crumbs={[{ label: category.name }]}>
            <Head title={`${category.name} · ${t('Help centre')}`}>
                {category.description && <meta name="description" content={category.description} />}
            </Head>
            <div className="mx-auto grid max-w-6xl gap-12 px-4 py-12 sm:px-6 lg:grid-cols-[1fr_16rem]">
                <div>
                    <div className="flex items-start gap-4">
                        <HelpIcon name={category.icon} className="size-14 [&>svg]:size-7" />
                        <div>
                            <h1 className="text-3xl font-extrabold tracking-tight">{category.name}</h1>
                            {category.description && <p className="mt-2 text-ink-500">{category.description}</p>}
                        </div>
                    </div>
                    {sections.length === 0 ? (
                        <p className="mt-10 text-ink-500">{t('There are no articles here yet.')}</p>
                    ) : (
                        <div className="mt-10 grid gap-10 md:grid-cols-2">
                            {sections.map((section) => (
                                <section key={section.name}>
                                    <h2 className="text-lg font-bold">{section.name}</h2>
                                    <ul className="mt-3 space-y-1">
                                        {section.articles.map((article) => (
                                            <li key={article.slug}>
                                                <Link
                                                    href={articleUrl(article.slug)}
                                                    className="flex gap-2 rounded-lg px-2 py-1.5 text-ink-700 hover:bg-slate-50 hover:text-brand-700"
                                                >
                                                    <span aria-hidden className="text-slate-300">
                                                        ▸
                                                    </span>
                                                    {article.title}
                                                </Link>
                                            </li>
                                        ))}
                                    </ul>
                                </section>
                            ))}
                        </div>
                    )}
                </div>
                {categories.length > 1 && (
                    <aside>
                        <h2 className="text-xs font-semibold tracking-wide text-slate-400 uppercase">
                            {t('Categories')}
                        </h2>
                        <ul className="mt-3 space-y-1">
                            {categories.map((other) => (
                                <li key={other.slug}>
                                    <Link
                                        href={categoryUrl(other.slug)}
                                        className={cx(
                                            'block rounded-lg px-3 py-2 text-sm',
                                            other.slug === category.slug
                                                ? 'bg-brand-50 font-semibold text-brand-700'
                                                : 'text-slate-600 hover:bg-slate-50',
                                        )}
                                    >
                                        {other.name}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    </aside>
                )}
            </div>
        </HelpLayout>
    );
}
