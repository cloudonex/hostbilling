import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { helpfulShare } from '@/components/HelpTabs';
import MarkdownEditor from '@/components/MarkdownEditor';
import TranslationsCard, {
    type ContentLanguage,
    draftsFrom,
    draftsToPayload,
    type TranslationField,
} from '@/components/TranslationsCard';
import { Button, Card, Checkbox, Field, Input, PageHeader, Select } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';

type Article = {
    uuid: string;
    slug: string;
    section: string;
    title: string;
    body: string;
    published: boolean;
    promoted: boolean;
    clients_only: boolean;
    sort: number;
    views: number;
    helpful: number;
    not_helpful: number;
    translations: Record<string, Record<string, unknown>>;
};

type SectionOption = { uuid: string; name: string; category: string };

export default function ArticleEditor({
    article,
    sections,
    content_languages,
}: {
    article: Article | null;
    sections: SectionOption[];
    content_languages: ContentLanguage[];
}) {
    const t = useT();
    const fields: TranslationField[] = [
        { key: 'title', label: t('Title'), original: article?.title },
        { key: 'body', label: t('Article'), kind: 'markdown' },
    ];
    const form = useForm({
        title: article?.title ?? '',
        slug: article?.slug ?? '',
        section: article?.section ?? sections[0]?.uuid ?? '',
        body: article?.body ?? '',
        published: article?.published ?? false,
        promoted: article?.promoted ?? false,
        clients_only: article?.clients_only ?? false,
        sort: article?.sort ?? 0,
        translations: draftsFrom(article?.translations, fields),
    });
    const categories = [...new Set(sections.map((section) => section.category))];

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, translations: draftsToPayload(data.translations, fields) }));
        if (article) form.put(`/admin/help-articles/${article.uuid}`, { preserveScroll: true });
        else form.post('/admin/help-articles');
    }

    return (
        <AdminLayout>
            <Head title={article ? article.title : t('New article')} />
            <Link href="/admin/help-articles" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                {t('← Help centre')}
            </Link>
            <PageHeader title={article ? t('Edit article') : t('New article')} />
            {sections.length === 0 ? (
                <Card className="p-6 text-sm text-slate-600">
                    {t('Articles live in sections. Add a category and a section first.')}{' '}
                    <Link href="/admin/help-categories" className="font-semibold text-brand-600">
                        {t('Categories & sections')}
                    </Link>
                </Card>
            ) : (
                <form onSubmit={submit} className="grid gap-6 lg:grid-cols-[1fr_20rem]">
                    <div className="min-w-0 space-y-6">
                        <Card className="space-y-5 p-5">
                            <Field label={t('Title')} error={form.errors.title}>
                                <Input
                                    value={form.data.title}
                                    onChange={(e) => form.setData('title', e.target.value)}
                                    placeholder={t('How do I…?')}
                                    autoFocus={!article}
                                />
                            </Field>
                            <Field label={t('Article')} error={form.errors.body} group>
                                <MarkdownEditor
                                    value={form.data.body}
                                    onChange={(body) => form.setData('body', body)}
                                    placeholder={t('Explain it step by step. Headings become the article’s contents.')}
                                />
                            </Field>
                        </Card>
                        {content_languages.length > 0 && (
                            <TranslationsCard
                                languages={content_languages}
                                value={form.data.translations}
                                onChange={(translations) => form.setData('translations', translations)}
                                fields={fields}
                            />
                        )}
                    </div>

                    <div className="space-y-6">
                        <Card className="space-y-4 p-5 lg:sticky lg:top-6">
                            <Field label={t('Section')} error={form.errors.section}>
                                <Select
                                    value={form.data.section}
                                    onChange={(e) => form.setData('section', e.target.value)}
                                >
                                    {categories.map((category) => (
                                        <optgroup key={category} label={category}>
                                            {sections
                                                .filter((section) => section.category === category)
                                                .map((section) => (
                                                    <option key={section.uuid} value={section.uuid}>
                                                        {section.name}
                                                    </option>
                                                ))}
                                        </optgroup>
                                    ))}
                                </Select>
                            </Field>
                            <Field
                                label={t('URL')}
                                error={form.errors.slug}
                                hint={article ? undefined : t('Left blank, it’s made from the title.')}
                            >
                                <div className="flex items-center rounded-lg border border-slate-200 bg-slate-50 ps-3 text-xs text-ink-500 focus-within:border-brand-500">
                                    /help/articles/
                                    <input
                                        value={form.data.slug}
                                        onChange={(e) => form.setData('slug', e.target.value)}
                                        className="h-10 min-w-0 flex-1 rounded-e-lg border-0 bg-white px-2 text-sm text-ink-900 outline-none"
                                    />
                                </div>
                            </Field>
                            <Field label={t('Order in section')} error={form.errors.sort}>
                                <Input
                                    type="number"
                                    value={form.data.sort}
                                    onChange={(e) => form.setData('sort', Number(e.target.value) || 0)}
                                />
                            </Field>
                            <div className="space-y-3 border-t border-slate-100 pt-4">
                                <Checkbox
                                    label={t('Published')}
                                    description={t('Visible in the help centre and its search.')}
                                    checked={form.data.published}
                                    onChange={(value) => form.setData('published', value)}
                                />
                                <Checkbox
                                    label={t('Promoted')}
                                    description={t('Listed under popular articles on the front page.')}
                                    checked={form.data.promoted}
                                    onChange={(value) => form.setData('promoted', value)}
                                />
                                <Checkbox
                                    label={t('Clients only')}
                                    description={t('Visitors must sign in to read it.')}
                                    checked={form.data.clients_only}
                                    onChange={(value) => form.setData('clients_only', value)}
                                />
                            </div>
                            <div className="flex items-center justify-between gap-2 border-t border-slate-100 pt-4">
                                {article ? (
                                    <a
                                        href={`/help/articles/${article.slug}`}
                                        target="_blank"
                                        rel="noreferrer"
                                        className="text-sm font-semibold text-brand-600"
                                    >
                                        {article.published ? t('View') : t('Preview')}
                                    </a>
                                ) : (
                                    <span />
                                )}
                                <Button type="submit" disabled={form.processing}>
                                    {form.data.published ? t('Save and publish') : t('Save draft')}
                                </Button>
                            </div>
                        </Card>
                        {article && (
                            <Card className="space-y-2 p-5 text-sm">
                                <p className="flex justify-between">
                                    <span className="text-ink-500">{t('Views')}</span>
                                    <span className="font-semibold tabular-nums">{article.views.toLocaleString()}</span>
                                </p>
                                <p className="flex justify-between">
                                    <span className="text-ink-500">{t('Found helpful')}</span>
                                    <span className="font-semibold tabular-nums">
                                        {helpfulShare(article.helpful, article.not_helpful)}{' '}
                                        <span className="font-normal text-slate-400">
                                            ({article.helpful}/{article.helpful + article.not_helpful})
                                        </span>
                                    </span>
                                </p>
                                <button
                                    type="button"
                                    className="pt-2 text-sm font-semibold text-rose-600"
                                    onClick={() =>
                                        window.confirm(t('Delete ":title"?', { title: article.title })) &&
                                        router.delete(`/admin/help-articles/${article.uuid}`)
                                    }
                                >
                                    {t('Delete article')}
                                </button>
                            </Card>
                        )}
                    </div>
                </form>
            )}
        </AdminLayout>
    );
}
