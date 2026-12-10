import { Head, router } from '@inertiajs/react';
import { type ReactNode, useEffect, useState } from 'react';

import type { ContentLanguage } from '@/components/TranslationsCard';
import { Button, Card, Checkbox, Field, Input, PageHeader, Select, cx } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';
import { groupUrl } from '@/types';

type Kind = 'page' | 'group' | 'link' | 'heading';

/** A menu item as saved by `support::navigation`. */
type Item = {
    id: string;
    kind: Kind;
    page_id?: number;
    group_id?: number;
    url?: string;
    label?: string;
    labels?: Record<string, string>;
    new_tab: boolean;
    children?: Item[];
};

type PageOption = { id: number; title: string; slug: string; published: boolean; is_home: boolean };
type GroupOption = { id: number; name: string; slug: string; storefront: 'hosting' | 'store'; hidden: boolean };
type Location = 'header' | 'footer';

type Props = {
    header: Item[];
    footer: Item[];
    pages: PageOption[];
    groups: GroupOption[];
    languages: ContentLanguage[];
};

const newId = () => Math.random().toString(36).slice(2, 14);

export default function Menus({ header, footer, pages, groups, languages }: Props) {
    const t = useT();
    const [menus, setMenus] = useState<Record<Location, Item[]>>({ header, footer });
    const [saved, setSaved] = useState(() => JSON.stringify({ header, footer }));
    const [location, setLocation] = useState<Location>('header');
    const [open, setOpen] = useState<string | null>(null);
    const [saving, setSaving] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const dirty = JSON.stringify(menus) !== saved;
    const items = menus[location];
    const setItems = (next: Item[]) => setMenus({ ...menus, [location]: next });

    useEffect(() => {
        const unload = (event: BeforeUnloadEvent) => {
            if (dirty) event.preventDefault();
        };
        window.addEventListener('beforeunload', unload);
        return () => window.removeEventListener('beforeunload', unload);
    }, [dirty]);

    function save() {
        setSaving(true);
        setError(null);
        const snapshot = JSON.stringify(menus);
        router.put('/admin/menus', menus, {
            preserveScroll: true,
            onSuccess: () => setSaved(snapshot),
            onError: (errors) => setError(errors.items ?? Object.values(errors)[0] ?? null),
            onFinish: () => setSaving(false),
        });
    }

    function add(parent?: string) {
        const item: Item = {
            id: newId(),
            kind: pages.length > 0 ? 'page' : 'link',
            page_id: pages.find((page) => page.published)?.id ?? pages[0]?.id,
            new_tab: false,
        };
        if (parent) {
            setItems(
                items.map((top) => (top.id === parent ? { ...top, children: [...(top.children ?? []), item] } : top)),
            );
        } else {
            setItems([...items, item]);
        }
        setOpen(item.id);
    }

    /** Applies a change to the item with this id, wherever it sits. */
    function update(id: string, change: (item: Item) => Item) {
        setItems(
            items.map((top) =>
                top.id === id
                    ? change(top)
                    : { ...top, children: top.children?.map((child) => (child.id === id ? change(child) : child)) },
            ),
        );
    }

    function remove(id: string) {
        setItems(
            items
                .filter((top) => top.id !== id)
                .map((top) => ({ ...top, children: top.children?.filter((child) => child.id !== id) })),
        );
    }

    function move(list: Item[], index: number, direction: -1 | 1): Item[] {
        const target = index + direction;
        if (target < 0 || target >= list.length) return list;
        const next = [...list];
        [next[index], next[target]] = [next[target], next[index]];
        return next;
    }

    /** Moves a top-level item (and its submenu) into the submenu of the item above it. */
    function indent(index: number) {
        if (index === 0) return;
        const item = items[index];
        const parent = items[index - 1];
        const next = items.filter((_, i) => i !== index);
        next[index - 1] = {
            ...parent,
            children: [...(parent.children ?? []), { ...item, children: undefined }, ...(item.children ?? [])],
        };
        setItems(next);
    }

    /** Moves a submenu item out to the top level, just after its parent. */
    function outdent(parentIndex: number, childIndex: number) {
        const parent = items[parentIndex];
        const child = parent.children![childIndex];
        const next = [...items];
        next[parentIndex] = { ...parent, children: parent.children!.filter((_, i) => i !== childIndex) };
        next.splice(parentIndex + 1, 0, child);
        setItems(next);
    }

    const row = (item: Item, controls: ReactNode, nested: boolean) => (
        <ItemRow
            key={item.id}
            item={item}
            nested={nested}
            open={open === item.id}
            onToggle={() => setOpen(open === item.id ? null : item.id)}
            onChange={(next) => update(item.id, () => next)}
            onRemove={() => remove(item.id)}
            controls={controls}
            pages={pages}
            groups={groups}
            languages={languages}
        />
    );

    return (
        <AdminLayout>
            <Head title={t('Menus')} />
            <PageHeader
                title={t('Menus')}
                description={t(
                    'The menus at the top and bottom of your website. Link pages, product groups or any web address.',
                )}
                actions={
                    <div className="flex items-center gap-3">
                        {dirty && (
                            <span className="text-xs whitespace-nowrap text-amber-600">{t('Unsaved changes')}</span>
                        )}
                        <Button onClick={save} disabled={saving || !dirty}>
                            {saving ? t('Saving…') : t('Save menus')}
                        </Button>
                    </div>
                }
            />

            <div className="mb-4 flex gap-1" role="tablist">
                {(['header', 'footer'] as const).map((name) => (
                    <button
                        key={name}
                        type="button"
                        role="tab"
                        aria-selected={location === name}
                        onClick={() => setLocation(name)}
                        className={cx(
                            'rounded-full px-4 py-1.5 text-sm font-semibold',
                            location === name ? 'bg-ink-900 text-white' : 'text-ink-500 hover:bg-slate-100',
                        )}
                    >
                        {name === 'header' ? t('Header menu') : t('Footer menu')}
                    </button>
                ))}
            </div>
            <p className="mb-4 text-sm text-ink-500">
                {location === 'header'
                    ? t('Items with submenu items open as a dropdown.')
                    : t('Each top-level item is a column, and its submenu items are the links listed under it.')}
            </p>
            {error && (
                <p className="mb-4 rounded-lg bg-rose-50 px-4 py-3 text-sm text-rose-700 ring-1 ring-rose-200">
                    {t.message(error)}
                </p>
            )}

            <div className="space-y-3">
                {items.length === 0 && (
                    <Card className="px-6 py-12 text-center text-sm text-ink-500">{t('This menu is empty.')}</Card>
                )}
                {items.map((item, index) => (
                    <Card key={item.id} className="overflow-hidden">
                        {row(
                            item,
                            <>
                                <IconButton
                                    label={t('Move up')}
                                    disabled={index === 0}
                                    onClick={() => setItems(move(items, index, -1))}
                                    d="M12 19V5M5 12l7-7 7 7"
                                />
                                <IconButton
                                    label={t('Move down')}
                                    disabled={index === items.length - 1}
                                    onClick={() => setItems(move(items, index, 1))}
                                    d="M12 5v14M5 12l7 7 7-7"
                                />
                                <IconButton
                                    label={t('Put in the submenu of the item above')}
                                    disabled={index === 0 || item.kind === 'heading'}
                                    onClick={() => indent(index)}
                                    d="M9 6l6 6-6 6"
                                    flip
                                />
                            </>,
                            false,
                        )}
                        {(item.children ?? []).length > 0 && (
                            <div className="space-y-px border-t border-slate-100 bg-slate-50/60 ps-8">
                                {item.children!.map((child, childIndex) =>
                                    row(
                                        child,
                                        <>
                                            <IconButton
                                                label={t('Move up')}
                                                disabled={childIndex === 0}
                                                onClick={() =>
                                                    update(item.id, (top) => ({
                                                        ...top,
                                                        children: move(top.children!, childIndex, -1),
                                                    }))
                                                }
                                                d="M12 19V5M5 12l7-7 7 7"
                                            />
                                            <IconButton
                                                label={t('Move down')}
                                                disabled={childIndex === item.children!.length - 1}
                                                onClick={() =>
                                                    update(item.id, (top) => ({
                                                        ...top,
                                                        children: move(top.children!, childIndex, 1),
                                                    }))
                                                }
                                                d="M12 5v14M5 12l7 7 7-7"
                                            />
                                            <IconButton
                                                label={t('Move out of the submenu')}
                                                onClick={() => outdent(index, childIndex)}
                                                d="M15 6l-6 6 6 6"
                                                flip
                                            />
                                        </>,
                                        true,
                                    ),
                                )}
                            </div>
                        )}
                        <div className="border-t border-slate-100 px-4 py-2 ps-12">
                            <button
                                type="button"
                                onClick={() => add(item.id)}
                                className="text-xs font-semibold text-brand-600 hover:text-brand-700"
                            >
                                + {t('Add submenu item')}
                            </button>
                        </div>
                    </Card>
                ))}
                <button
                    type="button"
                    onClick={() => add()}
                    className="w-full rounded-xl border-2 border-dashed border-slate-300 py-4 text-sm font-semibold text-ink-500 hover:border-brand-400 hover:bg-white hover:text-brand-700"
                >
                    + {t('Add menu item')}
                </button>
            </div>
        </AdminLayout>
    );
}

function ItemRow({
    item,
    nested,
    open,
    onToggle,
    onChange,
    onRemove,
    controls,
    pages,
    groups,
    languages,
}: {
    item: Item;
    nested: boolean;
    open: boolean;
    onToggle: () => void;
    onChange: (item: Item) => void;
    onRemove: () => void;
    controls: ReactNode;
    pages: PageOption[];
    groups: GroupOption[];
    languages: ContentLanguage[];
}) {
    const t = useT();
    const page = item.kind === 'page' ? pages.find((option) => option.id === item.page_id) : undefined;
    const group = item.kind === 'group' ? groups.find((option) => option.id === item.group_id) : undefined;
    const name = page?.title ?? group?.name;
    const kinds: Record<Kind, string> = {
        page: t('Page'),
        group: t('Product group'),
        link: t('Custom link'),
        heading: t('Dropdown heading'),
    };
    const target =
        item.kind === 'page'
            ? page
                ? page.is_home
                    ? '/'
                    : `/${page.slug}`
                : null
            : item.kind === 'group'
              ? group
                  ? groupUrl(group)
                  : null
              : item.kind === 'link'
                ? item.url
                : t('No link: opens its submenu');
    const warning =
        item.kind === 'page' && !page
            ? t('The page was deleted')
            : item.kind === 'page' && page && !page.published
              ? t('Page not published: hidden on the site')
              : item.kind === 'group' && !group
                ? t('The group was deleted')
                : item.kind === 'group' && group?.hidden
                  ? t('Group hidden: not shown on the site')
                  : item.kind === 'heading' && (item.children ?? []).length === 0 && !nested
                    ? t('Add submenu items, or it stays hidden')
                    : item.kind === 'heading' && nested
                      ? t('Headings only work at the top level')
                      : null;

    return (
        <div className={cx('bg-white', nested && 'border-b border-slate-100 last:border-b-0')}>
            <div className="flex items-center gap-2 px-3 py-2.5">
                <div className="flex shrink-0">{controls}</div>
                <button type="button" onClick={onToggle} className="min-w-0 flex-1 text-start" aria-expanded={open}>
                    <span className="flex flex-wrap items-center gap-2">
                        <span className="truncate font-semibold text-ink-900">
                            {item.label || name || t('Untitled')}
                        </span>
                        <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-medium text-ink-500">
                            {kinds[item.kind]}
                        </span>
                        {item.new_tab && <span className="text-xs text-ink-500">↗ {t('New tab')}</span>}
                    </span>
                    {(target || warning) && (
                        <span className="mt-0.5 block truncate text-xs">
                            {warning ? (
                                <span className="font-medium text-amber-700">{warning}</span>
                            ) : (
                                <span className="text-ink-500" dir="ltr">
                                    {target}
                                </span>
                            )}
                        </span>
                    )}
                </button>
                <Button size="sm" variant="ghost" onClick={onToggle}>
                    {open ? t('Done') : t('Edit')}
                </Button>
                <IconButton label={t('Remove')} onClick={onRemove} d="M6 6l12 12M18 6 6 18" danger />
            </div>
            {open && (
                <div className="grid gap-4 border-t border-slate-100 bg-slate-50/50 p-4 sm:grid-cols-2">
                    <Field label={t('Links to')}>
                        <Select
                            value={item.kind}
                            onChange={(event) => {
                                const kind = event.target.value as Kind;
                                onChange({
                                    ...item,
                                    kind,
                                    page_id: kind === 'page' ? (item.page_id ?? pages[0]?.id) : undefined,
                                    group_id: kind === 'group' ? (item.group_id ?? groups[0]?.id) : undefined,
                                    url: kind === 'link' ? (item.url ?? '') : undefined,
                                    new_tab: kind === 'heading' ? false : item.new_tab,
                                });
                            }}
                        >
                            <option value="page">{kinds.page}</option>
                            <option value="group">{kinds.group}</option>
                            <option value="link">{kinds.link}</option>
                            {!nested && <option value="heading">{kinds.heading}</option>}
                        </Select>
                    </Field>
                    {item.kind === 'page' && (
                        <Field label={t('Page')}>
                            <Select
                                value={String(item.page_id ?? '')}
                                onChange={(event) => onChange({ ...item, page_id: Number(event.target.value) })}
                            >
                                {!page && <option value="">{t('Choose a page')}</option>}
                                {pages.map((option) => (
                                    <option key={option.id} value={option.id}>
                                        {option.title}
                                        {option.published ? '' : ` (${t('Draft')})`}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                    )}
                    {item.kind === 'group' && (
                        <Field label={t('Product group')}>
                            <Select
                                value={String(item.group_id ?? '')}
                                onChange={(event) => onChange({ ...item, group_id: Number(event.target.value) })}
                            >
                                {!group && <option value="">{t('Choose a group')}</option>}
                                {groups.map((option) => (
                                    <option key={option.id} value={option.id}>
                                        {option.name}
                                        {option.hidden ? ` (${t('Hidden')})` : ''}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                    )}
                    {item.kind === 'link' && (
                        <Field
                            label={t('Web address')}
                            hint={t('A path on this site such as /contact, or a full address.')}
                        >
                            <Input
                                dir="ltr"
                                value={item.url ?? ''}
                                placeholder="https://"
                                onChange={(event) => onChange({ ...item, url: event.target.value })}
                            />
                        </Field>
                    )}
                    {item.kind === 'heading' && <div />}
                    <Field
                        label={t('Label')}
                        hint={
                            item.kind === 'page' || item.kind === 'group'
                                ? t("Leave blank to use the name, in each visitor's language.")
                                : undefined
                        }
                    >
                        <Input
                            value={item.label ?? ''}
                            placeholder={name ?? ''}
                            onChange={(event) => onChange({ ...item, label: event.target.value })}
                        />
                    </Field>
                    {item.kind !== 'heading' && (
                        <div className="flex items-end pb-2">
                            <Checkbox
                                label={t('Open in a new tab')}
                                checked={item.new_tab}
                                onChange={(new_tab) => onChange({ ...item, new_tab })}
                            />
                        </div>
                    )}
                    {languages.length > 0 && (
                        <div className="sm:col-span-2">
                            <p className="mb-2 text-sm font-medium text-ink-700">{t('Label in other languages')}</p>
                            <div className="grid gap-3 sm:grid-cols-2">
                                {languages.map((language) => (
                                    <Input
                                        key={language.code}
                                        dir={language.dir}
                                        lang={language.code}
                                        aria-label={language.name}
                                        value={item.labels?.[language.code] ?? ''}
                                        placeholder={language.name}
                                        onChange={(event) =>
                                            onChange({
                                                ...item,
                                                labels: { ...item.labels, [language.code]: event.target.value },
                                            })
                                        }
                                    />
                                ))}
                            </div>
                        </div>
                    )}
                </div>
            )}
        </div>
    );
}

function IconButton({
    label,
    onClick,
    d,
    disabled,
    danger,
    flip,
}: {
    label: string;
    onClick: () => void;
    d: string;
    disabled?: boolean;
    danger?: boolean;
    /** Mirror in right-to-left layouts, for arrows that point along the line. */
    flip?: boolean;
}) {
    return (
        <button
            type="button"
            title={label}
            aria-label={label}
            disabled={disabled}
            onClick={onClick}
            className={cx(
                'grid size-8 place-items-center rounded-md transition disabled:opacity-25 disabled:hover:bg-transparent',
                danger ? 'text-ink-500 hover:bg-rose-50 hover:text-rose-600' : 'text-ink-500 hover:bg-slate-100',
            )}
        >
            <svg
                viewBox="0 0 24 24"
                className={cx('size-4', flip && 'rtl:-scale-x-100')}
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
            >
                <path d={d} />
            </svg>
        </button>
    );
}
