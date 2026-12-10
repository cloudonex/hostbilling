import { Head, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import HelpIcon from '@/components/HelpIcon';
import HelpTabs from '@/components/HelpTabs';
import TranslationsCard, {
    type ContentLanguage,
    draftsFrom,
    draftsToPayload,
    type TranslationField,
} from '@/components/TranslationsCard';
import { Button, Card, cx, Empty, Field, Input, Modal, PageHeader, Select } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';

type Translations = Record<string, Record<string, unknown>>;
type Section = { uuid: string; name: string; sort: number; articles: number; translations: Translations };
type Category = {
    uuid: string;
    slug: string;
    name: string;
    description: string | null;
    icon: string;
    sort: number;
    translations: Translations;
    sections: Section[];
};

type Editing =
    | { kind: 'category'; category: Category | null }
    | { kind: 'section'; section: Section | null; category: string };

export default function Structure({
    categories,
    content_languages,
    icons,
}: {
    categories: Category[];
    content_languages: ContentLanguage[];
    icons: string[];
}) {
    const t = useT();
    const [editing, setEditing] = useState<Editing | null>(null);

    return (
        <AdminLayout>
            <Head title={t('Categories & sections')} />
            <PageHeader
                title={t('Help centre')}
                description={t('Categories group sections, and sections group articles.')}
                actions={
                    <Button onClick={() => setEditing({ kind: 'category', category: null })}>
                        {t('Add category')}
                    </Button>
                }
            />
            <HelpTabs current="structure" />
            {categories.length === 0 ? (
                <Card>
                    <Empty
                        title={t('No categories yet')}
                        description={t('Start with broad topics such as Getting started, Billing or Email.')}
                    />
                </Card>
            ) : (
                <div className="grid gap-5 lg:grid-cols-2">
                    {categories.map((category) => (
                        <Card key={category.uuid}>
                            <div className="flex items-start gap-4 border-b border-slate-100 p-5">
                                <HelpIcon name={category.icon} />
                                <div className="min-w-0 flex-1">
                                    <p className="font-semibold">{category.name}</p>
                                    <p className="text-xs text-slate-400">/help/categories/{category.slug}</p>
                                    {category.description && (
                                        <p className="mt-1 text-sm text-ink-500">{category.description}</p>
                                    )}
                                </div>
                                <Button
                                    variant="ghost"
                                    size="sm"
                                    onClick={() => setEditing({ kind: 'category', category })}
                                >
                                    {t('Edit')}
                                </Button>
                            </div>
                            <ul className="divide-y divide-slate-100">
                                {category.sections.map((section) => (
                                    <li
                                        key={section.uuid}
                                        className="flex items-center justify-between gap-3 px-5 py-3 text-sm"
                                    >
                                        <span>
                                            <span className="font-medium">{section.name}</span>
                                            <span className="ms-2 text-xs text-slate-400">
                                                {section.articles === 1
                                                    ? t('1 article')
                                                    : t(':count articles', { count: section.articles })}
                                            </span>
                                        </span>
                                        <Button
                                            variant="ghost"
                                            size="sm"
                                            onClick={() =>
                                                setEditing({ kind: 'section', section, category: category.uuid })
                                            }
                                        >
                                            {t('Edit')}
                                        </Button>
                                    </li>
                                ))}
                            </ul>
                            <div className="p-3">
                                <Button
                                    variant="ghost"
                                    size="sm"
                                    onClick={() =>
                                        setEditing({ kind: 'section', section: null, category: category.uuid })
                                    }
                                >
                                    + {t('Add section')}
                                </Button>
                            </div>
                        </Card>
                    ))}
                </div>
            )}
            {editing?.kind === 'category' && (
                <CategoryForm
                    category={editing.category}
                    icons={icons}
                    languages={content_languages}
                    onClose={() => setEditing(null)}
                />
            )}
            {editing?.kind === 'section' && (
                <SectionForm
                    section={editing.section}
                    category={editing.category}
                    categories={categories}
                    languages={content_languages}
                    onClose={() => setEditing(null)}
                />
            )}
        </AdminLayout>
    );
}

function CategoryForm({
    category,
    icons,
    languages,
    onClose,
}: {
    category: Category | null;
    icons: string[];
    languages: ContentLanguage[];
    onClose: () => void;
}) {
    const t = useT();
    const fields: TranslationField[] = [
        { key: 'name', label: t('Name'), original: category?.name },
        { key: 'description', label: t('Description'), original: category?.description },
    ];
    const form = useForm({
        name: category?.name ?? '',
        slug: category?.slug ?? '',
        description: category?.description ?? '',
        icon: category?.icon ?? 'book',
        sort: category?.sort ?? 0,
        translations: draftsFrom(category?.translations, fields),
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, translations: draftsToPayload(data.translations, fields) }));
        const options = { onSuccess: onClose, preserveScroll: true };
        if (category) form.put(`/admin/help-categories/${category.uuid}`, options);
        else form.post('/admin/help-categories', options);
    }

    return (
        <Modal open onClose={onClose} title={category ? t('Edit category') : t('Add category')} wide>
            <form onSubmit={submit} className="space-y-4">
                <div className="grid gap-4 sm:grid-cols-[1fr_8rem]">
                    <Field label={t('Name')} error={form.errors.name}>
                        <Input
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            autoFocus
                        />
                    </Field>
                    <Field label={t('Order')} error={form.errors.sort}>
                        <Input
                            type="number"
                            value={form.data.sort}
                            onChange={(e) => form.setData('sort', Number(e.target.value) || 0)}
                        />
                    </Field>
                </div>
                <Field label={t('Description')} error={form.errors.description}>
                    <Input
                        value={form.data.description}
                        onChange={(e) => form.setData('description', e.target.value)}
                    />
                </Field>
                <Field label={t('URL slug')} error={form.errors.slug} hint={t('Left blank, it’s made from the name.')}>
                    <Input value={form.data.slug} onChange={(e) => form.setData('slug', e.target.value)} />
                </Field>
                <fieldset>
                    <legend className="mb-1.5 text-sm font-medium text-ink-700">{t('Icon')}</legend>
                    <div className="flex flex-wrap gap-2">
                        {icons.map((icon) => (
                            <button
                                key={icon}
                                type="button"
                                aria-label={icon}
                                aria-pressed={form.data.icon === icon}
                                onClick={() => form.setData('icon', icon)}
                                className={cx(
                                    'rounded-xl p-0.5 ring-2',
                                    form.data.icon === icon
                                        ? 'ring-brand-500'
                                        : 'ring-transparent hover:ring-slate-200',
                                )}
                            >
                                <HelpIcon name={icon} />
                            </button>
                        ))}
                    </div>
                    {form.errors.icon && (
                        <p className="mt-1 text-xs font-medium text-rose-600">{t.message(form.errors.icon)}</p>
                    )}
                </fieldset>
                {languages.length > 0 && (
                    <details className="rounded-xl border border-slate-200 p-4">
                        <summary className="cursor-pointer text-sm font-semibold text-ink-700">
                            {t('Translations')}
                        </summary>
                        <div className="mt-4">
                            <TranslationsCard
                                flat
                                languages={languages}
                                value={form.data.translations}
                                onChange={(translations) => form.setData('translations', translations)}
                                fields={fields}
                            />
                        </div>
                    </details>
                )}
                <ModalActions
                    onClose={onClose}
                    processing={form.processing}
                    onDelete={
                        category &&
                        (() =>
                            window.confirm(t('Delete ":title"?', { title: category.name })) &&
                            router.delete(`/admin/help-categories/${category.uuid}`, { onSuccess: onClose }))
                    }
                />
            </form>
        </Modal>
    );
}

function SectionForm({
    section,
    category,
    categories,
    languages,
    onClose,
}: {
    section: Section | null;
    category: string;
    categories: Category[];
    languages: ContentLanguage[];
    onClose: () => void;
}) {
    const t = useT();
    const fields: TranslationField[] = [{ key: 'name', label: t('Name'), original: section?.name }];
    const form = useForm({
        category,
        name: section?.name ?? '',
        sort: section?.sort ?? 0,
        translations: draftsFrom(section?.translations, fields),
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, translations: draftsToPayload(data.translations, fields) }));
        const options = { onSuccess: onClose, preserveScroll: true };
        if (section) form.put(`/admin/help-sections/${section.uuid}`, options);
        else form.post('/admin/help-sections', options);
    }

    return (
        <Modal open onClose={onClose} title={section ? t('Edit section') : t('Add section')}>
            <form onSubmit={submit} className="space-y-4">
                <Field label={t('Name')} error={form.errors.name}>
                    <Input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} autoFocus />
                </Field>
                <div className="grid gap-4 sm:grid-cols-[1fr_8rem]">
                    <Field label={t('Category')} error={form.errors.category}>
                        <Select value={form.data.category} onChange={(e) => form.setData('category', e.target.value)}>
                            {categories.map((option) => (
                                <option key={option.uuid} value={option.uuid}>
                                    {option.name}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label={t('Order')} error={form.errors.sort}>
                        <Input
                            type="number"
                            value={form.data.sort}
                            onChange={(e) => form.setData('sort', Number(e.target.value) || 0)}
                        />
                    </Field>
                </div>
                {languages.length > 0 && (
                    <details className="rounded-xl border border-slate-200 p-4">
                        <summary className="cursor-pointer text-sm font-semibold text-ink-700">
                            {t('Translations')}
                        </summary>
                        <div className="mt-4">
                            <TranslationsCard
                                flat
                                languages={languages}
                                value={form.data.translations}
                                onChange={(translations) => form.setData('translations', translations)}
                                fields={fields}
                            />
                        </div>
                    </details>
                )}
                <ModalActions
                    onClose={onClose}
                    processing={form.processing}
                    onDelete={
                        section &&
                        (() =>
                            window.confirm(t('Delete ":title"?', { title: section.name })) &&
                            router.delete(`/admin/help-sections/${section.uuid}`, { onSuccess: onClose }))
                    }
                />
            </form>
        </Modal>
    );
}

function ModalActions({
    onClose,
    processing,
    onDelete,
}: {
    onClose: () => void;
    processing: boolean;
    onDelete: (() => void) | null;
}) {
    const t = useT();

    return (
        <div className="flex items-center justify-between gap-2 pt-2">
            {onDelete ? (
                <button type="button" onClick={onDelete} className="text-sm font-semibold text-rose-600">
                    {t('Delete')}
                </button>
            ) : (
                <span />
            )}
            <div className="flex gap-2">
                <Button type="button" variant="secondary" onClick={onClose}>
                    {t('Cancel')}
                </Button>
                <Button type="submit" disabled={processing}>
                    {t('Save')}
                </Button>
            </div>
        </div>
    );
}
