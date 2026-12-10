import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useMemo, useState } from 'react';

import BlockFields from '@/components/blocks/BlockFields';
import BlockView from '@/components/blocks/BlockView';
import {
    BLOCKS,
    CATEGORY_LABELS,
    type Block,
    type BlockContext,
    type BlockType,
    blockDef,
    newBlock,
} from '@/components/blocks/definitions';
import Flash from '@/components/Flash';
import type { ContentLanguage } from '@/components/TranslationsCard';
import { Button, Checkbox, Field, Input, Modal, Select, Textarea, cx } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

type EditablePage = {
    id: number;
    slug: string;
    title: string;
    seo_title: string | null;
    meta_description: string | null;
    published: boolean;
    is_home: boolean;
    show_in_header: boolean;
    show_in_footer: boolean;
    sort: number;
    blocks: Block[];
    translations: Record<string, Partial<Version>>;
};

/** One language's version of the page. Blank text and missing blocks fall back to the default. */
type Version = { title: string; seo_title: string; meta_description: string; blocks: Block[] };

type Props = {
    page: EditablePage | null;
    context: BlockContext;
    reserved: string[];
    content_languages: ContentLanguage[];
};

export default function Edit(props: Props) {
    return <Editor key={props.page?.id ?? 'new'} {...props} />;
}

function Editor({ page, context, reserved, content_languages }: Props) {
    const t = useT();
    const { app } = usePage<SharedProps>().props;
    const form = useForm({
        title: page?.title ?? '',
        slug: page?.slug ?? '',
        seo_title: page?.seo_title ?? '',
        meta_description: page?.meta_description ?? '',
        published: page?.published ?? false,
        is_home: page?.is_home ?? false,
        show_in_header: page?.show_in_header ?? false,
        show_in_footer: page?.show_in_footer ?? false,
        sort: page?.sort ?? 0,
    });
    // Blocks and translations live outside the Inertia form: their free-form JSON is too deep for its types.
    const [defaultBlocks, setDefaultBlocks] = useState<Block[]>(page?.blocks ?? []);
    const [translations, setTranslations] = useState<Record<string, Partial<Version>>>(page?.translations ?? {});
    const snapshotOf = (list: Block[], versions: Record<string, Partial<Version>>) => JSON.stringify([list, versions]);
    const [saved, setSaved] = useState(() => snapshotOf(page?.blocks ?? [], page?.translations ?? {}));
    // '' edits the default language; a code edits that language's version.
    const [locale, setLocale] = useState('');
    const language = content_languages.find((item) => item.code === locale);
    const version = locale ? (translations[locale] ?? {}) : null;
    const setVersion = (patch: Partial<Version>) =>
        setTranslations((all) => ({ ...all, [locale]: { ...all[locale], ...patch } }));
    // The canvas edits whichever language is picked; a language without its own blocks shows the default ones.
    const ownBlocks = !version || (version.blocks?.length ?? 0) > 0;
    const blocks = version?.blocks?.length ? version.blocks : defaultBlocks;
    const setBlocks = (next: Block[]) => (version ? setVersion({ blocks: next }) : setDefaultBlocks(next));
    const blocksError = (form.errors as Record<string, string | undefined>).blocks;
    const dirty = form.isDirty || snapshotOf(defaultBlocks, translations) !== saved;
    const [selected, setSelected] = useState<string | null>(null);
    const [tab, setTab] = useState<'block' | 'page'>(page ? 'block' : 'page');
    const [inserting, setInserting] = useState<number | null>(null);
    const current = blocks.find((block) => block.id === selected) ?? null;
    const slugPreview = useMemo(() => slugify(form.data.slug || form.data.title), [form.data.slug, form.data.title]);
    const slugReserved = reserved.includes(slugPreview);
    const publicUrl = form.data.is_home ? '/' : `/${slugPreview}`;

    function save() {
        const snapshot = snapshotOf(defaultBlocks, translations);
        form.transform((data) => ({ ...data, blocks: defaultBlocks, translations }));
        const options = {
            preserveScroll: true,
            onSuccess: () => {
                form.setDefaults();
                setSaved(snapshot);
            },
            onError: (errors: Record<string, string>) => {
                if (Object.keys(errors).some((key) => key !== 'blocks')) setTab('page');
            },
        };
        if (page) form.put(`/admin/pages/${page.id}`, options);
        else form.post('/admin/pages', options);
    }

    useEffect(() => {
        const keydown = (event: KeyboardEvent) => {
            if ((event.metaKey || event.ctrlKey) && event.key === 's') {
                event.preventDefault();
                save();
            }
        };
        const unload = (event: BeforeUnloadEvent) => {
            if (dirty) event.preventDefault();
        };
        const removeBefore = router.on('before', (event) => {
            const visit = event.detail.visit;
            if (dirty && visit.method === 'get' && !form.processing) {
                return window.confirm(t('You have unsaved changes. Leave without saving?'));
            }
        });
        window.addEventListener('keydown', keydown);
        window.addEventListener('beforeunload', unload);
        return () => {
            window.removeEventListener('keydown', keydown);
            window.removeEventListener('beforeunload', unload);
            removeBefore();
        };
    });

    const updateBlock = (id: string, data: Block['data']) =>
        setBlocks(blocks.map((block) => (block.id === id ? { ...block, data } : block)));
    const move = (index: number, direction: -1 | 1) => {
        const target = index + direction;
        if (target < 0 || target >= blocks.length) return;
        const next = [...blocks];
        [next[index], next[target]] = [next[target], next[index]];
        setBlocks(next);
    };
    const insert = (type: BlockType) => {
        const block = newBlock(type);
        const at = inserting ?? blocks.length;
        setBlocks([...blocks.slice(0, at), block, ...blocks.slice(at)]);
        setInserting(null);
        setSelected(block.id);
        setTab('block');
    };

    return (
        <div className="min-h-screen bg-slate-100">
            <Head title={page ? t('Edit :title', { title: page.title }) : t('New page')} />
            <header className="sticky top-0 z-30 flex h-14 items-center gap-3 border-b border-slate-200 bg-white px-4">
                <Link
                    href="/admin/pages"
                    className="rounded-lg px-2 py-1.5 text-sm font-medium text-ink-500 hover:bg-slate-100 hover:text-ink-900"
                >
                    <span className="inline-block rtl:-scale-x-100">←</span> {t('Pages')}
                </Link>
                <span className="h-5 w-px bg-slate-200" />
                <p className="min-w-0 truncate font-semibold">{form.data.title || t('Untitled page')}</p>
                <span
                    className={cx(
                        'rounded-full px-2 py-0.5 text-xs font-medium ring-1 ring-inset',
                        form.data.published
                            ? 'bg-emerald-50 text-emerald-700 ring-emerald-600/20'
                            : 'bg-slate-100 text-slate-600 ring-slate-500/20',
                    )}
                >
                    {form.data.published ? t('Published') : t('Draft')}
                </span>
                <div className="ms-auto flex items-center gap-2">
                    {content_languages.length > 0 && (
                        <Select
                            aria-label={t('Language')}
                            className="w-auto py-1 text-sm"
                            value={locale}
                            onChange={(event) => {
                                setLocale(event.target.value);
                                setSelected(null);
                            }}
                        >
                            <option value="">{t('Default language')}</option>
                            {content_languages.map((item) => (
                                <option key={item.code} value={item.code}>
                                    {item.name}
                                </option>
                            ))}
                        </Select>
                    )}
                    {dirty && (
                        <span className="hidden text-xs whitespace-nowrap text-amber-600 sm:inline">
                            {t('Unsaved changes')}
                        </span>
                    )}
                    {page && (
                        <a
                            href={publicUrl}
                            target="_blank"
                            rel="noreferrer"
                            className="rounded-lg px-3 whitespace-nowrap py-1.5 text-sm font-medium text-ink-700 hover:bg-slate-100"
                        >
                            {t('View page')} ↗
                        </a>
                    )}
                    <Button
                        size="sm"
                        onClick={save}
                        disabled={form.processing || (!!page && !dirty)}
                        title={t('Save (⌘S)')}
                    >
                        {form.processing ? t('Saving…') : page ? t('Save') : t('Create page')}
                    </Button>
                </div>
            </header>

            <div className="flex flex-col lg:flex-row">
                <main
                    className="min-w-0 flex-1 p-4 sm:p-6"
                    onClick={() => setSelected(null)}
                    dir={language?.dir}
                    lang={language?.code}
                >
                    {language && (
                        <div className="mx-auto mb-4 flex max-w-6xl flex-wrap items-center gap-3 rounded-xl bg-brand-50 px-4 py-3 text-sm text-brand-900 ring-1 ring-brand-200">
                            <p className="flex-1">
                                {ownBlocks
                                    ? t(':language visitors see these blocks.', { language: language.name })
                                    : t(':language visitors see the default blocks. Copy them to translate.', {
                                          language: language.name,
                                      })}
                            </p>
                            {ownBlocks ? (
                                <Button
                                    size="sm"
                                    variant="secondary"
                                    onClick={(event) => {
                                        event.stopPropagation();
                                        if (
                                            window.confirm(
                                                t("Remove this language's blocks and show the default ones?"),
                                            )
                                        )
                                            setVersion({ blocks: [] });
                                    }}
                                >
                                    {t('Use default blocks')}
                                </Button>
                            ) : (
                                <Button
                                    size="sm"
                                    onClick={(event) => {
                                        event.stopPropagation();
                                        setVersion({ blocks: structuredClone(defaultBlocks) });
                                    }}
                                >
                                    {t('Copy blocks to translate')}
                                </Button>
                            )}
                        </div>
                    )}
                    <div className={cx(!ownBlocks && 'pointer-events-none opacity-60')}>
                        <div className="mx-auto max-w-6xl overflow-hidden rounded-xl bg-white shadow-sm ring-1 ring-slate-200">
                            <div className="flex items-center gap-2 border-b border-slate-100 bg-slate-50 px-4 py-2 text-xs text-ink-500">
                                <span className="flex gap-1">
                                    <span className="size-2.5 rounded-full bg-slate-300" />
                                    <span className="size-2.5 rounded-full bg-slate-300" />
                                    <span className="size-2.5 rounded-full bg-slate-300" />
                                </span>
                                <span className="truncate">
                                    {app.name} · {publicUrl}
                                </span>
                            </div>
                            {blocks.length === 0 ? (
                                <div className="grid place-items-center px-6 py-24 text-center">
                                    <p className="font-display text-xl font-bold">{t('This page is empty')}</p>
                                    <p className="mt-2 max-w-sm text-sm text-ink-500">
                                        {t(
                                            'Build it from blocks: a hero, formatted text, pricing plans, FAQs and more.',
                                        )}
                                    </p>
                                    <Button
                                        className="mt-6"
                                        onClick={(event) => {
                                            event.stopPropagation();
                                            setInserting(0);
                                        }}
                                    >
                                        {t('Add your first block')}
                                    </Button>
                                </div>
                            ) : (
                                blocks.map((block, index) => (
                                    <CanvasBlock
                                        key={block.id}
                                        block={block}
                                        context={context}
                                        selected={selected === block.id}
                                        first={index === 0}
                                        last={index === blocks.length - 1}
                                        onSelect={() => {
                                            setSelected(block.id);
                                            setTab('block');
                                        }}
                                        onChange={(data) => updateBlock(block.id, data)}
                                        onMove={(direction) => move(index, direction)}
                                        onDuplicate={() => {
                                            const copy = { ...structuredClone(block), id: newBlock(block.type).id };
                                            setBlocks([
                                                ...blocks.slice(0, index + 1),
                                                copy,
                                                ...blocks.slice(index + 1),
                                            ]);
                                            setSelected(copy.id);
                                        }}
                                        onRemove={() => {
                                            setBlocks(blocks.filter((existing) => existing.id !== block.id));
                                            setSelected(null);
                                        }}
                                        onInsertAfter={() => setInserting(index + 1)}
                                    />
                                ))
                            )}
                        </div>
                        {blocks.length > 0 && (
                            <div className="mx-auto mt-4 max-w-6xl">
                                <button
                                    type="button"
                                    onClick={(event) => {
                                        event.stopPropagation();
                                        setInserting(blocks.length);
                                    }}
                                    className="w-full rounded-xl border-2 border-dashed border-slate-300 py-4 text-sm font-semibold text-ink-500 hover:border-brand-400 hover:bg-white hover:text-brand-700"
                                >
                                    + {t('Add block')}
                                </button>
                            </div>
                        )}
                        {blocksError && (
                            <p className="mx-auto mt-3 max-w-6xl text-sm text-rose-600">{t.message(blocksError)}</p>
                        )}
                    </div>
                </main>

                <aside className="w-full shrink-0 border-t border-slate-200 bg-white lg:sticky lg:top-14 lg:h-[calc(100vh-3.5rem)] lg:w-96 lg:overflow-y-auto lg:border-t-0 lg:border-s">
                    <div className="sticky top-0 z-10 grid grid-cols-2 border-b border-slate-200 bg-white">
                        <TabButton active={tab === 'block'} onClick={() => setTab('block')}>
                            {t('Block')}
                        </TabButton>
                        <TabButton active={tab === 'page'} onClick={() => setTab('page')}>
                            {t('Page settings')}
                            {(form.errors.title || form.errors.slug) && (
                                <span className="ms-1.5 inline-block size-2 rounded-full bg-rose-500" />
                            )}
                        </TabButton>
                    </div>
                    <div className="p-5">
                        {tab === 'page' && version && language ? (
                            <VersionSettings
                                language={language}
                                version={version}
                                original={form.data}
                                onChange={setVersion}
                            />
                        ) : tab === 'page' ? (
                            <PageSettings
                                form={form}
                                slugPreview={slugPreview}
                                slugReserved={slugReserved}
                                appName={app.name}
                                page={page}
                            />
                        ) : current ? (
                            <BlockSettings
                                block={current}
                                context={context}
                                onChange={(data) => updateBlock(current.id, data)}
                            />
                        ) : (
                            <Outline blocks={blocks} onSelect={setSelected} onMove={move} />
                        )}
                    </div>
                </aside>
            </div>

            <BlockPicker open={inserting !== null} onClose={() => setInserting(null)} onPick={insert} />
            <Flash />
        </div>
    );
}

function CanvasBlock({
    block,
    context,
    selected,
    first,
    last,
    onSelect,
    onChange,
    onMove,
    onDuplicate,
    onRemove,
    onInsertAfter,
}: {
    block: Block;
    context: BlockContext;
    selected: boolean;
    first: boolean;
    last: boolean;
    onSelect: () => void;
    onChange: (data: Block['data']) => void;
    onMove: (direction: -1 | 1) => void;
    onDuplicate: () => void;
    onRemove: () => void;
    onInsertAfter: () => void;
}) {
    const t = useT();
    const def = blockDef(block.type);

    return (
        <div
            className={cx('group/block relative', selected && 'z-10')}
            onClick={(event) => {
                event.stopPropagation();
                if (!selected) onSelect();
            }}
            onClickCapture={(event) => {
                if ((event.target as HTMLElement).closest('a')) event.preventDefault();
            }}
            onSubmitCapture={(event) => event.preventDefault()}
        >
            <div
                className={cx(
                    'pointer-events-none absolute inset-0 z-20 ring-inset',
                    selected ? 'ring-2 ring-sky-500' : 'group-hover/block:ring-2 group-hover/block:ring-sky-300',
                )}
            />
            <div
                className={cx(
                    'absolute top-2 end-2 z-30 flex items-center gap-0.5 rounded-lg bg-ink-900 p-1 text-white shadow-lg',
                    selected ? 'flex' : 'hidden group-hover/block:flex',
                )}
            >
                <span className="px-2 text-xs font-semibold">{def && t(def.label)}</span>
                <BarButton label={t('Move up')} disabled={first} onClick={() => onMove(-1)}>
                    ↑
                </BarButton>
                <BarButton label={t('Move down')} disabled={last} onClick={() => onMove(1)}>
                    ↓
                </BarButton>
                <BarButton label={t('Duplicate')} onClick={onDuplicate}>
                    ⧉
                </BarButton>
                <BarButton label={t('Delete')} onClick={onRemove}>
                    🗑
                </BarButton>
            </div>
            <div className={cx(block.type !== 'rich_text' || !selected ? 'pointer-events-none' : '')}>
                <BlockView block={block} context={context} onChange={selected ? onChange : undefined} />
            </div>
            <button
                type="button"
                onClick={(event) => {
                    event.stopPropagation();
                    onInsertAfter();
                }}
                className="absolute -bottom-3 left-1/2 z-30 hidden h-6 -translate-x-1/2 items-center rounded-full bg-brand-600 px-3 text-xs font-semibold text-white shadow group-hover/block:flex"
            >
                + {t('Add block')}
            </button>
        </div>
    );
}

function BarButton({
    label,
    disabled,
    onClick,
    children,
}: {
    label: string;
    disabled?: boolean;
    onClick: () => void;
    children: ReactNode;
}) {
    return (
        <button
            type="button"
            title={label}
            aria-label={label}
            disabled={disabled}
            onClick={(event) => {
                event.stopPropagation();
                onClick();
            }}
            className="grid size-7 place-items-center rounded-md text-sm hover:bg-white/15 disabled:opacity-30"
        >
            {children}
        </button>
    );
}

function BlockSettings({
    block,
    context,
    onChange,
}: {
    block: Block;
    context: BlockContext;
    onChange: (data: Block['data']) => void;
}) {
    const t = useT();
    const def = blockDef(block.type);
    if (!def) return null;

    return (
        <div>
            <p className="font-display text-lg font-bold">{t(def.label)}</p>
            <p className="mt-1 mb-5 text-sm text-ink-500">{t(def.description)}</p>
            {block.type === 'rich_text' && (
                <p className="mb-4 rounded-lg bg-brand-50 px-3 py-2 text-sm text-brand-800">
                    {t('Type straight into the block on the page. Paste or drop images to upload them.')}
                </p>
            )}
            <BlockFields fields={def.fields} data={block.data} onChange={onChange} context={context} />
        </div>
    );
}

function Outline({
    blocks,
    onSelect,
    onMove,
}: {
    blocks: Block[];
    onSelect: (id: string) => void;
    onMove: (index: number, direction: -1 | 1) => void;
}) {
    const t = useT();

    return (
        <div>
            <p className="font-display text-lg font-bold">{t('Page outline')}</p>
            <p className="mt-1 mb-4 text-sm text-ink-500">{t('Click a block on the page, or here, to edit it.')}</p>
            <ol className="space-y-1.5">
                {blocks.map((block, index) => (
                    <li
                        key={block.id}
                        className="flex items-center gap-1 rounded-lg border border-slate-200 px-2 py-1.5"
                    >
                        <span className="w-5 text-xs text-ink-500">{index + 1}</span>
                        <button
                            type="button"
                            onClick={() => onSelect(block.id)}
                            className="flex-1 truncate text-start text-sm font-medium hover:text-brand-700"
                        >
                            {t(blockDef(block.type)?.label ?? '')}
                            <span className="ms-2 font-normal text-ink-500">{summary(block)}</span>
                        </button>
                        <button
                            type="button"
                            aria-label={t('Move up')}
                            onClick={() => onMove(index, -1)}
                            className="grid size-6 place-items-center rounded text-xs text-ink-500 hover:bg-slate-100"
                        >
                            ↑
                        </button>
                        <button
                            type="button"
                            aria-label={t('Move down')}
                            onClick={() => onMove(index, 1)}
                            className="grid size-6 place-items-center rounded text-xs text-ink-500 hover:bg-slate-100"
                        >
                            ↓
                        </button>
                    </li>
                ))}
            </ol>
            {blocks.length === 0 && <p className="text-sm text-ink-500">{t('No blocks yet.')}</p>}
        </div>
    );
}

function summary(block: Block): string {
    const heading = block.data.heading;
    if (typeof heading === 'string' && heading) return heading;
    if (typeof block.data.html === 'string')
        return block.data.html
            .replace(/<[^>]+>/g, ' ')
            .trim()
            .slice(0, 40);
    return '';
}

type PageForm = ReturnType<
    typeof useForm<{
        title: string;
        slug: string;
        seo_title: string;
        meta_description: string;
        published: boolean;
        is_home: boolean;
        show_in_header: boolean;
        show_in_footer: boolean;
        sort: number;
    }>
>;

function VersionSettings({
    language,
    version,
    original,
    onChange,
}: {
    language: ContentLanguage;
    version: Partial<Version>;
    original: { title: string; seo_title: string; meta_description: string };
    onChange: (patch: Partial<Version>) => void;
}) {
    const t = useT();

    return (
        <div className="space-y-5" dir={language.dir} lang={language.code}>
            <p className="text-sm text-ink-500">
                {t(':language version. Blank fields show the default text.', { language: language.name })}
            </p>
            <Field label={t('Title')}>
                <Input
                    value={version.title ?? ''}
                    placeholder={original.title}
                    onChange={(event) => onChange({ title: event.target.value })}
                />
            </Field>
            <Field label={t('SEO title')}>
                <Input
                    value={version.seo_title ?? ''}
                    placeholder={original.seo_title}
                    onChange={(event) => onChange({ seo_title: event.target.value })}
                />
            </Field>
            <Field label={t('Meta description')}>
                <Textarea
                    rows={3}
                    value={version.meta_description ?? ''}
                    placeholder={original.meta_description}
                    onChange={(event) => onChange({ meta_description: event.target.value })}
                />
            </Field>
        </div>
    );
}

function PageSettings({
    form,
    slugPreview,
    slugReserved,
    appName,
    page,
}: {
    form: PageForm;
    slugPreview: string;
    slugReserved: boolean;
    appName: string;
    page: EditablePage | null;
}) {
    const t = useT();
    const description = form.data.meta_description;
    const searchTitle = form.data.seo_title || `${form.data.title || t('Untitled')} | ${appName}`;

    return (
        <div className="space-y-5">
            <Field label={t('Title')} error={form.errors.title}>
                <Input
                    value={form.data.title}
                    onChange={(event) => form.setData('title', event.target.value)}
                    autoFocus={!page}
                />
            </Field>
            {!form.data.is_home && (
                <Field
                    label={t('URL')}
                    error={
                        form.errors.slug ??
                        (slugReserved ? t('":url" is used by the site itself.', { url: `/${slugPreview}` }) : undefined)
                    }
                    hint={t('Your page will live at :url', { url: `/${slugPreview || '…'}` })}
                >
                    <div className="flex items-center rounded-lg border border-slate-300 bg-slate-50 focus-within:border-brand-500 focus-within:ring-2 focus-within:ring-brand-500/20">
                        <span className="ps-3 text-sm text-ink-500">/</span>
                        <input
                            value={form.data.slug}
                            placeholder={slugify(form.data.title) || 'about-us'}
                            onChange={(event) =>
                                form.setData('slug', event.target.value.toLowerCase().replace(/[^a-z0-9-]/g, '-'))
                            }
                            className="h-10 w-full rounded-e-lg border-0 bg-white px-1 text-sm focus:ring-0 focus:outline-none"
                        />
                    </div>
                </Field>
            )}
            <div className="space-y-3 rounded-lg border border-slate-200 p-4">
                <Checkbox
                    label={t('Published')}
                    description={t('Drafts are only visible here.')}
                    checked={form.data.published}
                    onChange={(value) => form.setData('published', value)}
                />
                <Checkbox
                    label={t('Use as home page')}
                    description={t('Replaces the current home page at /.')}
                    checked={form.data.is_home}
                    onChange={(value) => form.setData('is_home', value)}
                />
                {!form.data.is_home && (
                    <>
                        <Checkbox
                            label={t('Show in header menu')}
                            checked={form.data.show_in_header}
                            onChange={(value) => form.setData('show_in_header', value)}
                        />
                        <Checkbox
                            label={t('Show in footer')}
                            checked={form.data.show_in_footer}
                            onChange={(value) => form.setData('show_in_footer', value)}
                        />
                    </>
                )}
            </div>
            <Field label={t('Menu order')} hint={t('Lower numbers come first.')}>
                <Input
                    type="number"
                    value={form.data.sort}
                    onChange={(event) => form.setData('sort', Number(event.target.value) || 0)}
                />
            </Field>

            <div className="border-t border-slate-100 pt-5">
                <p className="text-sm font-semibold">{t('Search engines')}</p>
                <div className="mt-3 rounded-lg border border-slate-200 p-3">
                    <p className="truncate text-xs text-emerald-700">
                        {typeof window !== 'undefined' ? window.location.host : ''}
                        {form.data.is_home ? '' : `/${slugPreview}`}
                    </p>
                    <p className="truncate text-base text-[#1a0dab]">{searchTitle}</p>
                    <p className="line-clamp-2 text-xs text-ink-500">
                        {description || t('Add a meta description to control the text search engines show.')}
                    </p>
                </div>
            </div>
            <Field label={t('SEO title')} hint={t('Leave blank to use the page title.')} error={form.errors.seo_title}>
                <Input
                    value={form.data.seo_title}
                    onChange={(event) => form.setData('seo_title', event.target.value)}
                />
            </Field>
            <Field
                label={t('Meta description')}
                error={form.errors.meta_description}
                hint={
                    <span className={cx(description.length > 160 && 'text-amber-600')}>
                        {t(':count/160 characters recommended', { count: description.length })}
                    </span>
                }
            >
                <Textarea
                    rows={3}
                    value={description}
                    onChange={(event) => form.setData('meta_description', event.target.value)}
                />
            </Field>

            {page && !page.is_home && (
                <div className="border-t border-slate-100 pt-5">
                    <button
                        type="button"
                        onClick={() => {
                            if (window.confirm(t('Delete ":title"? This can\'t be undone.', { title: page.title }))) {
                                router.delete(`/admin/pages/${page.id}`);
                            }
                        }}
                        className="text-sm font-semibold text-rose-600 hover:text-rose-700"
                    >
                        {t('Delete page')}
                    </button>
                </div>
            )}
        </div>
    );
}

function BlockPicker({
    open,
    onClose,
    onPick,
}: {
    open: boolean;
    onClose: () => void;
    onPick: (type: BlockType) => void;
}) {
    const t = useT();
    const categories = ['Layout', 'Content', 'Store', 'Marketing'] as const;

    return (
        <Modal open={open} onClose={onClose} title={t('Add a block')} wide>
            <div className="space-y-6">
                {categories.map((category) => (
                    <div key={category}>
                        <p className="mb-2 text-xs font-semibold tracking-wide text-ink-500 uppercase">
                            {t(CATEGORY_LABELS[category])}
                        </p>
                        <div className="grid gap-2 sm:grid-cols-2">
                            {BLOCKS.filter((def) => def.category === category).map((def) => (
                                <button
                                    key={def.type}
                                    type="button"
                                    onClick={() => onPick(def.type)}
                                    className="rounded-xl border border-slate-200 p-4 text-start transition hover:border-brand-400 hover:bg-brand-50/50"
                                >
                                    <p className="font-semibold">{t(def.label)}</p>
                                    <p className="mt-1 text-xs text-ink-500">{t(def.description)}</p>
                                </button>
                            ))}
                        </div>
                    </div>
                ))}
            </div>
        </Modal>
    );
}

function TabButton({ active, onClick, children }: { active: boolean; onClick: () => void; children: ReactNode }) {
    return (
        <button
            type="button"
            onClick={onClick}
            className={cx(
                'flex items-center justify-center border-b-2 py-3 text-sm font-semibold',
                active ? 'border-brand-600 text-brand-700' : 'border-transparent text-ink-500 hover:text-ink-900',
            )}
        >
            {children}
        </button>
    );
}

function slugify(value: string): string {
    return value
        .toLowerCase()
        .normalize('NFKD')
        .replace(/[̀-ͯ]/g, '')
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '');
}
