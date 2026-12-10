import { Head, Link, router } from '@inertiajs/react';

import HelpTabs, { helpfulShare } from '@/components/HelpTabs';
import ListFilters from '@/components/ListFilters';
import {
    ButtonLink,
    Card,
    Empty,
    PageHeader,
    Pagination,
    Select,
    Stat,
    StatusBadge,
    Table,
    Td,
    Th,
} from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDate } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Meta } from '@/types';

type Row = {
    uuid: string;
    slug: string;
    title: string;
    section: string;
    category: string;
    published: boolean;
    promoted: boolean;
    clients_only: boolean;
    views: number;
    helpful: number;
    not_helpful: number;
    updated_at: string;
};

type Stats = { published: number; drafts: number; views: number; helpful: number; not_helpful: number };

export default function Articles({
    articles,
    stats,
    categories,
    meta,
}: {
    articles: Row[];
    stats: Stats;
    categories: { uuid: string; name: string }[];
    meta: Meta & { category: string | null };
}) {
    const t = useT();
    const extra = { category: meta.category };

    return (
        <AdminLayout>
            <Head title={t('Help centre')} />
            <PageHeader
                title={t('Help centre')}
                description={t('Articles that answer questions before they become tickets.')}
                actions={
                    <div className="flex gap-2">
                        <a
                            href="/help"
                            target="_blank"
                            rel="noreferrer"
                            className="inline-flex h-10 items-center rounded-lg px-3 text-sm font-semibold text-brand-600 hover:bg-brand-50"
                        >
                            {t('View help centre')}
                        </a>
                        <ButtonLink href="/admin/help-articles/create">{t('New article')}</ButtonLink>
                    </div>
                }
            />
            <HelpTabs current="articles" />
            <div className="mb-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <Stat label={t('Published')} value={stats.published} />
                <Stat label={t('Drafts')} value={stats.drafts} />
                <Stat label={t('Views')} value={stats.views.toLocaleString()} />
                <Stat
                    label={t('Found helpful')}
                    value={helpfulShare(stats.helpful, stats.not_helpful)}
                    hint={t(':count votes', { count: stats.helpful + stats.not_helpful })}
                />
            </div>
            <Card>
                <ListFilters path="/admin/help-articles" meta={meta} statuses={['published', 'draft']} extra={extra} />
                {categories.length > 1 && (
                    <div className="border-b border-slate-100 px-5 py-3 [&>select]:w-56">
                        <Select
                            aria-label={t('Category')}
                            value={meta.category ?? ''}
                            onChange={(e) =>
                                router.get(
                                    '/admin/help-articles',
                                    Object.fromEntries(
                                        Object.entries({
                                            q: meta.q,
                                            status: meta.status,
                                            category: e.target.value,
                                        }).filter(([, value]) => value),
                                    ) as Record<string, string>,
                                    { preserveState: true },
                                )
                            }
                        >
                            <option value="">{t('All categories')}</option>
                            {categories.map((category) => (
                                <option key={category.uuid} value={category.uuid}>
                                    {category.name}
                                </option>
                            ))}
                        </Select>
                    </div>
                )}
                {articles.length === 0 ? (
                    <Empty
                        title={meta.q || meta.status || meta.category ? t('No articles match') : t('No articles yet')}
                        description={t('Write guides for the questions your team answers most.')}
                        action={
                            categories.length === 0 ? (
                                <ButtonLink href="/admin/help-categories" variant="secondary">
                                    {t('Add a category first')}
                                </ButtonLink>
                            ) : (
                                <ButtonLink href="/admin/help-articles/create">{t('New article')}</ButtonLink>
                            )
                        }
                    />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Article')}</Th>
                                <Th>{t('Status')}</Th>
                                <Th className="text-end">{t('Views')}</Th>
                                <Th className="text-end">{t('Helpful')}</Th>
                                <Th>{t('Updated')}</Th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {articles.map((article) => (
                                <tr key={article.uuid} className="hover:bg-slate-50/60">
                                    <Td>
                                        <Link
                                            href={`/admin/help-articles/${article.uuid}/edit`}
                                            className="font-semibold text-ink-900 hover:text-brand-700"
                                        >
                                            {article.title}
                                        </Link>
                                        <div className="mt-0.5 flex flex-wrap items-center gap-2 text-xs text-ink-500">
                                            {article.category} › {article.section}
                                            {article.promoted && (
                                                <span className="rounded-full bg-brand-50 px-1.5 text-brand-700">
                                                    {t('Promoted')}
                                                </span>
                                            )}
                                            {article.clients_only && (
                                                <span className="rounded-full bg-slate-100 px-1.5">
                                                    {t('Clients only')}
                                                </span>
                                            )}
                                        </div>
                                    </Td>
                                    <Td>
                                        <StatusBadge status={article.published ? 'published' : 'draft'} />
                                    </Td>
                                    <Td className="text-end tabular-nums">{article.views.toLocaleString()}</Td>
                                    <Td className="text-end tabular-nums">
                                        {helpfulShare(article.helpful, article.not_helpful)}
                                    </Td>
                                    <Td className="whitespace-nowrap text-ink-500">{formatDate(article.updated_at)}</Td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
                <Pagination meta={meta} path="/admin/help-articles" extra={extra} />
            </Card>
        </AdminLayout>
    );
}
