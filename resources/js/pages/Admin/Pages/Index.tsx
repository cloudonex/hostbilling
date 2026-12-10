import { Head, Link, router } from '@inertiajs/react';

import { ButtonLink, Card, Empty, PageHeader, StatusBadge, Table, Td, Th } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDate } from '@/lib/format';
import { useT } from '@/lib/i18n';

type PageRow = {
    id: number;
    uuid: string;
    slug: string;
    title: string;
    published: boolean;
    is_home: boolean;
    show_in_header: boolean;
    show_in_footer: boolean;
    blocks: number;
    updated_at: string;
};

export default function Index({ pages, reserved }: { pages: PageRow[]; reserved: string[] }) {
    const t = useT();
    return (
        <AdminLayout>
            <Head title={t('Pages')} />
            <PageHeader
                title={t('Pages')}
                description={t(
                    'Build storefront pages from blocks. Every page is served from the site root, e.g. /about-us.',
                )}
                actions={<ButtonLink href="/admin/pages/create">{t('New page')}</ButtonLink>}
            />
            <Card>
                {pages.length === 0 ? (
                    <Empty
                        title={t('No pages yet')}
                        description={t('Create your first page.')}
                        action={<ButtonLink href="/admin/pages/create">{t('New page')}</ButtonLink>}
                    />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Page')}</Th>
                                <Th>{t('URL')}</Th>
                                <Th>{t('Menus')}</Th>
                                <Th>{t('Updated')}</Th>
                                <Th>{t('Status')}</Th>
                                <Th />
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {pages.map((page) => {
                                const url = page.is_home ? '/' : `/${page.slug}`;
                                return (
                                    <tr key={page.id} className="hover:bg-slate-50/60">
                                        <Td>
                                            <Link
                                                href={`/admin/pages/${page.uuid}/edit`}
                                                className="font-semibold hover:text-brand-700"
                                            >
                                                {page.title}
                                            </Link>
                                            <span className="block text-xs text-ink-500">
                                                {page.blocks === 1
                                                    ? t('1 block')
                                                    : t(':count blocks', { count: page.blocks })}
                                                {page.is_home && ` · ${t('Home page')}`}
                                            </span>
                                        </Td>
                                        <Td>
                                            <a
                                                href={url}
                                                target="_blank"
                                                rel="noreferrer"
                                                className="font-mono text-xs text-brand-600 hover:underline"
                                            >
                                                {url}
                                            </a>
                                        </Td>
                                        <Td className="text-xs text-ink-500">
                                            {[page.show_in_header && t('Header'), page.show_in_footer && t('Footer')]
                                                .filter(Boolean)
                                                .join(', ') || '—'}
                                        </Td>
                                        <Td>{formatDate(page.updated_at)}</Td>
                                        <Td>
                                            <StatusBadge status={page.published ? 'published' : 'draft'} />
                                        </Td>
                                        <Td className="text-end whitespace-nowrap">
                                            <ButtonLink
                                                href={`/admin/pages/${page.uuid}/edit`}
                                                variant="ghost"
                                                size="sm"
                                            >
                                                {t('Edit')}
                                            </ButtonLink>
                                            {!page.is_home && (
                                                <button
                                                    type="button"
                                                    onClick={() =>
                                                        window.confirm(
                                                            t('Delete ":title"? This can\'t be undone.', {
                                                                title: page.title,
                                                            }),
                                                        ) && router.delete(`/admin/pages/${page.uuid}`)
                                                    }
                                                    className="h-8 rounded-lg px-3 text-xs font-semibold text-ink-500 hover:bg-rose-50 hover:text-rose-700"
                                                >
                                                    {t('Delete')}
                                                </button>
                                            )}
                                        </Td>
                                    </tr>
                                );
                            })}
                        </tbody>
                    </Table>
                )}
            </Card>
            <details className="mt-4 text-sm text-ink-500">
                <summary className="cursor-pointer">{t('Reserved URLs')}</summary>
                <p className="mt-2">
                    {t("These addresses belong to the store and client area, so pages can't use them:")}{' '}
                    <span className="font-mono text-xs">{reserved.map((slug) => `/${slug}`).join(', ')}</span>
                </p>
            </details>
        </AdminLayout>
    );
}
