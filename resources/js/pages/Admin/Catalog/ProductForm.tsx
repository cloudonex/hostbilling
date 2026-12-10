import { Head, Link, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import { Button, Card, CardHeader, Checkbox, Field, Input, PageHeader, Select, Textarea } from '@/components/ui';
import MarkdownEditor from '@/components/MarkdownEditor';
import MediaPicker, { Thumb } from '@/components/MediaPicker';
import TranslationsCard, {
    type ContentLanguage,
    draftsFrom,
    draftsToPayload,
    type TranslationField,
} from '@/components/TranslationsCard';
import AdminLayout from '@/layouts/AdminLayout';
import { fromCents, toCents } from '@/lib/format';
import { tk, useT } from '@/lib/i18n';
import { formatBytes } from '@/lib/upload';
import type { CustomField, Group, Media, ModuleInfo, Price, ProductOption, ServerOption } from '@/types';

type Product = {
    id: number;
    uuid: string;
    group_id: number;
    kind: string;
    name: string;
    slug: string;
    tagline: string | null;
    description: string | null;
    features: string[];
    badge: string | null;
    module: string;
    module_config: { package?: string | null };
    server_id: number | null;
    auto_setup: boolean;
    requires_domain: boolean;
    free_domain: boolean;
    stock: number | null;
    hidden: boolean;
    sort: number;
    welcome_email: string | null;
    delivery: string;
    delivery_note: string | null;
    download_url: string | null;
    download_media_id: number | null;
    allow_quantity: boolean;
    max_quantity: number | null;
    custom_fields: CustomField[];
    translations: Record<string, Record<string, unknown>>;
};

type Props = {
    product: Product | null;
    prices: Price[];
    options: ProductOption[];
    groups: Group[];
    servers: ServerOption[];
    modules: ModuleInfo[];
    cycles: [string, string][];
    kinds: { value: string; label: string; hosting: boolean }[];
    license_stock: number;
    download_file: Media | null;
    content_languages: ContentLanguage[];
};

type FieldDraft = { label: string; kind: string; required: boolean; hint: string; choices: string };

const DELIVERIES = [
    { value: 'manual', label: tk('Staff fulfil it'), hint: tk('The order waits for your team to activate it.') },
    {
        value: 'instant',
        label: tk('Instant on payment'),
        hint: tk('Activates and emails the customer as soon as it is paid.'),
    },
    {
        value: 'license',
        label: tk('Licence key from pool'),
        hint: tk('Assigns one key per unit from the pool below, then activates.'),
    },
];

const FIELD_KINDS = [
    ['text', tk('Short text')],
    ['textarea', tk('Long text')],
    ['url', tk('Web address')],
    ['email', tk('Email')],
    ['select', tk('Choice list')],
    ['checkbox', tk('Checkbox')],
];

type PriceDraft = {
    cycle: string;
    enabled: boolean;
    price: string;
    renew_price: string;
    setup_fee: string;
    list_price: string;
};
type OptionDraft = {
    name: string;
    kind: string;
    required: boolean;
    choices: { label: string; value: string; monthly: string }[];
};

export default function ProductForm({
    product,
    prices,
    options,
    groups,
    servers,
    modules,
    cycles,
    kinds,
    license_stock,
    download_file,
    content_languages,
}: Props) {
    const t = useT();
    const translationFields: TranslationField[] = [
        { key: 'name', label: t('Name'), original: product?.name },
        { key: 'tagline', label: t('Tagline'), original: product?.tagline },
        { key: 'features', label: t('Features'), kind: 'lines', original: product?.features.join('\n') },
        { key: 'description', label: t('Description'), kind: 'markdown', original: product?.description },
        { key: 'badge', label: t('Badge'), original: product?.badge },
        {
            key: 'delivery_note',
            label: t('Instructions for the customer'),
            kind: 'markdown',
            compact: true,
            original: product?.delivery_note,
        },
        {
            key: 'welcome_email',
            label: t('Welcome email text'),
            kind: 'markdown',
            compact: true,
            original: product?.welcome_email,
        },
    ];
    const [downloadFile, setDownloadFile] = useState<Media | null>(download_file);
    const [pickingDownload, setPickingDownload] = useState(false);
    const form = useForm({
        group_id: String(product?.group_id ?? groups[0]?.id ?? ''),
        kind: product?.kind ?? 'shared',
        name: product?.name ?? '',
        slug: product?.slug ?? '',
        tagline: product?.tagline ?? '',
        description: product?.description ?? '',
        features: (product?.features ?? []).join('\n'),
        badge: product?.badge ?? '',
        module: product?.module ?? 'manual',
        module_package: product?.module_config?.package ?? '',
        server_id: product?.server_id ? String(product.server_id) : '',
        auto_setup: product?.auto_setup ?? false,
        requires_domain: product?.requires_domain ?? true,
        free_domain: product?.free_domain ?? false,
        stock: product?.stock != null ? String(product.stock) : '',
        hidden: product?.hidden ?? false,
        sort: String(product?.sort ?? 0),
        welcome_email: product?.welcome_email ?? '',
        delivery: product?.delivery ?? 'manual',
        delivery_note: product?.delivery_note ?? '',
        download_url: product?.download_url ?? '',
        download_media_id: product?.download_media_id ?? null,
        allow_quantity: product?.allow_quantity ?? false,
        max_quantity: product?.max_quantity != null ? String(product.max_quantity) : '',
        new_license_keys: '',
        translations: draftsFrom(product?.translations, translationFields),
        custom_fields: (product?.custom_fields ?? []).map((field): FieldDraft => ({
            label: field.label,
            kind: field.kind,
            required: field.required,
            hint: field.hint ?? '',
            choices: field.choices.join('\n'),
        })),
        prices: cycles.map(([cycle]): PriceDraft => {
            const price = prices.find((item) => item.cycle === cycle);
            return {
                cycle,
                enabled: Boolean(price),
                price: fromCents(price?.price ?? null),
                renew_price: fromCents(price?.renew_price ?? null),
                setup_fee: fromCents(price?.setup_fee ?? null),
                list_price: fromCents(price?.list_price ?? null),
            };
        }),
        options: options.map((option): OptionDraft => ({
            name: option.name,
            kind: option.kind,
            required: option.required,
            choices: option.choices.map((choice) => ({
                label: choice.label,
                value: choice.value,
                monthly: fromCents(choice.monthly),
            })),
        })),
    });
    const errors = form.errors as Record<string, string>;
    const deliveryHint = DELIVERIES.find((item) => item.value === form.data.delivery)?.hint;
    const hosting = kinds.find((kind) => kind.value === form.data.kind)?.hosting ?? true;
    const setKind = (kind: string) => {
        const isHosting = kinds.find((item) => item.value === kind)?.hosting ?? true;
        form.setData((data) => ({
            ...data,
            kind,
            ...(isHosting ? {} : { requires_domain: false, free_domain: false }),
        }));
    };
    const setField = (index: number, patch: Partial<FieldDraft>) =>
        form.setData(
            'custom_fields',
            form.data.custom_fields.map((field, i) => (i === index ? { ...field, ...patch } : field)),
        );
    const setPrice = (index: number, patch: Partial<PriceDraft>) =>
        form.setData(
            'prices',
            form.data.prices.map((price, i) => (i === index ? { ...price, ...patch } : price)),
        );
    const setOption = (index: number, patch: Partial<OptionDraft>) =>
        form.setData(
            'options',
            form.data.options.map((option, i) => (i === index ? { ...option, ...patch } : option)),
        );

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            group_id: Number(data.group_id),
            slug: data.slug || data.name,
            tagline: data.tagline || null,
            description: data.description || null,
            features: data.features
                .split('\n')
                .map((line) => line.trim())
                .filter(Boolean),
            badge: data.badge || null,
            module_package: data.module_package || null,
            server_id: data.server_id ? Number(data.server_id) : null,
            stock: data.stock === '' ? null : Number(data.stock),
            sort: Number(data.sort) || 0,
            welcome_email: data.welcome_email || null,
            delivery_note: data.delivery_note || null,
            download_url: data.download_url || null,
            max_quantity: data.allow_quantity && data.max_quantity ? Number(data.max_quantity) : null,
            new_license_keys: data.new_license_keys || null,
            translations: draftsToPayload(data.translations, translationFields),
            custom_fields: data.custom_fields.map((field) => ({
                label: field.label,
                kind: field.kind,
                required: field.required,
                hint: field.hint || null,
                choices: field.kind === 'select' ? field.choices.split('\n') : [],
            })),
            prices: data.prices
                .filter((price) => price.enabled)
                .map((price) => ({
                    cycle: price.cycle,
                    price: toCents(price.price),
                    renew_price: price.cycle === 'onetime' ? 0 : toCents(price.renew_price || price.price),
                    setup_fee: toCents(price.setup_fee),
                    list_price: price.list_price ? toCents(price.list_price) : null,
                })),
            options: data.options.map((option) => ({
                ...option,
                choices: option.choices.map((choice) => ({
                    label: choice.label,
                    value: choice.value || choice.label.toLowerCase().replace(/[^a-z0-9]+/g, '-'),
                    monthly: toCents(choice.monthly),
                })),
            })),
        }));
        if (product)
            form.put(`/admin/products/${product.uuid}`, {
                preserveScroll: true,
                onSuccess: () => form.setData('new_license_keys', ''),
            });
        else form.post('/admin/products');
    }

    return (
        <AdminLayout>
            <Head title={product ? t('Edit :name', { name: product.name }) : t('New product')} />
            <Link href="/admin/products" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                <span className="inline-block rtl:-scale-x-100">←</span> {t('Products')}
            </Link>
            <PageHeader
                title={product ? t('Edit :name', { name: product.name }) : t('New product')}
                description={product ? `/order/${product.slug}` : undefined}
            />
            {Object.keys(errors).length > 0 && (
                <div className="mb-6 rounded-2xl border border-rose-200 bg-rose-50 px-5 py-4 text-sm text-rose-900">
                    <p className="font-semibold">{t("The product wasn't saved. Please fix the following:")}</p>
                    <ul className="mt-2 list-disc space-y-1 ps-5">
                        {Object.entries(errors).map(([key, message]) => (
                            <li key={key}>{t.message(message)}</li>
                        ))}
                    </ul>
                </div>
            )}
            <form onSubmit={submit} className="grid gap-6 xl:grid-cols-3">
                <div className="space-y-6 xl:col-span-2">
                    <Card>
                        <CardHeader title={t('Details')} />
                        <div className="grid gap-4 p-5 sm:grid-cols-2">
                            <Field label={t('Name')} error={errors.name}>
                                <Input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} />
                            </Field>
                            <Field label={t('Slug')} error={errors.slug}>
                                <Input
                                    placeholder={t('auto from name')}
                                    value={form.data.slug}
                                    onChange={(e) => form.setData('slug', e.target.value)}
                                />
                            </Field>
                            <Field label={t('Group')}>
                                <Select
                                    value={form.data.group_id}
                                    onChange={(e) => form.setData('group_id', e.target.value)}
                                >
                                    {groups.map((group) => (
                                        <option key={group.id} value={group.id}>
                                            {group.name}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                            <Field label={t('Type')}>
                                <Select value={form.data.kind} onChange={(e) => setKind(e.target.value)}>
                                    <optgroup label={t('Hosting')}>
                                        {kinds
                                            .filter((kind) => kind.hosting)
                                            .map((kind) => (
                                                <option key={kind.value} value={kind.value}>
                                                    {kind.label}
                                                </option>
                                            ))}
                                    </optgroup>
                                    <optgroup label={t('Services, apps and other products')}>
                                        {kinds
                                            .filter((kind) => !kind.hosting)
                                            .map((kind) => (
                                                <option key={kind.value} value={kind.value}>
                                                    {kind.label}
                                                </option>
                                            ))}
                                    </optgroup>
                                </Select>
                            </Field>
                            <Field label={t('Tagline')} className="sm:col-span-2">
                                <Input
                                    value={form.data.tagline}
                                    onChange={(e) => form.setData('tagline', e.target.value)}
                                />
                            </Field>
                            <Field
                                group
                                label={t('Description')}
                                hint={t(
                                    'Shown with the plan on the store. Supports headings, lists, links and tables.',
                                )}
                                className="sm:col-span-2"
                            >
                                <MarkdownEditor
                                    value={form.data.description}
                                    onChange={(value) => form.setData('description', value)}
                                    placeholder={t('What does this plan include, and who is it for?')}
                                />
                            </Field>
                            <Field label={t('Features')} hint={t('One per line')} className="sm:col-span-2">
                                <Textarea
                                    rows={7}
                                    value={form.data.features}
                                    onChange={(e) => form.setData('features', e.target.value)}
                                />
                            </Field>
                            <Field label={t('Badge')} hint={t('e.g. "Most popular"')}>
                                <Input
                                    value={form.data.badge}
                                    onChange={(e) => form.setData('badge', e.target.value)}
                                />
                            </Field>
                            <div className="grid grid-cols-2 gap-3">
                                <Field label={t('Sort')}>
                                    <Input
                                        inputMode="numeric"
                                        value={form.data.sort}
                                        onChange={(e) => form.setData('sort', e.target.value)}
                                    />
                                </Field>
                                <Field label={t('Stock')} hint={t('Blank = unlimited')}>
                                    <Input
                                        inputMode="numeric"
                                        value={form.data.stock}
                                        onChange={(e) => form.setData('stock', e.target.value)}
                                    />
                                </Field>
                            </div>
                        </div>
                    </Card>

                    <TranslationsCard
                        languages={content_languages}
                        value={form.data.translations}
                        onChange={(translations) => form.setData('translations', translations)}
                        fields={translationFields}
                        questions={(product?.custom_fields ?? []).map(({ key, label, hint }) => ({ key, label, hint }))}
                    />

                    <Card>
                        <CardHeader
                            title={t('Pricing')}
                            description={t(
                                'Enable the billing periods you sell, or a one-time price for work and lifetime licences. List price shows as a crossed-out price.',
                            )}
                        />
                        <div className="overflow-x-auto p-5">
                            <table className="w-full text-sm">
                                <thead>
                                    <tr className="text-start text-xs font-semibold tracking-wide text-ink-500 uppercase">
                                        <th className="pb-2">{t('Period')}</th>
                                        <th className="pb-2">{t('Price')}</th>
                                        <th className="pb-2">{t('Renews at')}</th>
                                        <th className="pb-2">{t('Setup fee')}</th>
                                        <th className="pb-2">{t('List price')}</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {form.data.prices.map((price, index) => (
                                        <tr key={price.cycle}>
                                            <td className="py-1.5 pe-3">
                                                <label className="flex items-center gap-2 font-medium">
                                                    <input
                                                        type="checkbox"
                                                        className="accent-brand-600"
                                                        checked={price.enabled}
                                                        onChange={(e) => setPrice(index, { enabled: e.target.checked })}
                                                    />
                                                    {cycles[index][1]}
                                                </label>
                                            </td>
                                            {(['price', 'renew_price', 'setup_fee', 'list_price'] as const).map(
                                                (key) => (
                                                    <td key={key} className="py-1.5 pe-2">
                                                        <Input
                                                            className="h-9 w-28"
                                                            inputMode="decimal"
                                                            disabled={
                                                                !price.enabled ||
                                                                (price.cycle === 'onetime' && key === 'renew_price')
                                                            }
                                                            placeholder={
                                                                price.cycle === 'onetime' && key === 'renew_price'
                                                                    ? t('never')
                                                                    : undefined
                                                            }
                                                            value={
                                                                price.cycle === 'onetime' && key === 'renew_price'
                                                                    ? ''
                                                                    : price[key]
                                                            }
                                                            onChange={(e) => setPrice(index, { [key]: e.target.value })}
                                                        />
                                                    </td>
                                                ),
                                            )}
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                            {errors.prices && (
                                <p className="mt-2 text-sm font-medium text-rose-600">{t.message(errors.prices)}</p>
                            )}
                        </div>
                    </Card>

                    <Card>
                        <CardHeader
                            title={t('Configurable options')}
                            description={t(
                                'Location, operating system, add-ons. Prices are per month and scale with the billing period; on one-time prices they are charged once.',
                            )}
                            actions={
                                <Button
                                    type="button"
                                    variant="secondary"
                                    size="sm"
                                    onClick={() =>
                                        form.setData('options', [
                                            ...form.data.options,
                                            {
                                                name: '',
                                                kind: 'select',
                                                required: true,
                                                choices: [{ label: '', value: '', monthly: '0.00' }],
                                            },
                                        ])
                                    }
                                >
                                    {t('Add option')}
                                </Button>
                            }
                        />
                        <div className="space-y-5 p-5">
                            {form.data.options.length === 0 && (
                                <p className="text-sm text-ink-500">{t('No options.')}</p>
                            )}
                            {form.data.options.map((option, index) => (
                                <div key={index} className="rounded-xl border border-slate-200 p-4">
                                    <div className="grid gap-3 sm:grid-cols-[1fr_160px_auto]">
                                        <Input
                                            placeholder={t('Option name, e.g. Server location')}
                                            value={option.name}
                                            onChange={(e) => setOption(index, { name: e.target.value })}
                                        />
                                        <Select
                                            value={option.kind}
                                            onChange={(e) => setOption(index, { kind: e.target.value })}
                                        >
                                            <option value="select">{t('Choice list')}</option>
                                            <option value="checkbox">{t('Checkbox add-on')}</option>
                                        </Select>
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="md"
                                            onClick={() =>
                                                form.setData(
                                                    'options',
                                                    form.data.options.filter((_, i) => i !== index),
                                                )
                                            }
                                        >
                                            {t('Remove')}
                                        </Button>
                                    </div>
                                    <div className="mt-3 space-y-2">
                                        {option.choices.map((choice, choiceIndex) => {
                                            const setChoice = (patch: Partial<typeof choice>) =>
                                                setOption(index, {
                                                    choices: option.choices.map((item, i) =>
                                                        i === choiceIndex ? { ...item, ...patch } : item,
                                                    ),
                                                });
                                            return (
                                                <div
                                                    key={choiceIndex}
                                                    className="grid grid-cols-[1fr_140px_110px_32px] gap-2"
                                                >
                                                    <Input
                                                        className="h-9"
                                                        placeholder={t('Label')}
                                                        value={choice.label}
                                                        onChange={(e) => setChoice({ label: e.target.value })}
                                                    />
                                                    <Input
                                                        className="h-9"
                                                        placeholder={t('value')}
                                                        value={choice.value}
                                                        onChange={(e) => setChoice({ value: e.target.value })}
                                                    />
                                                    <Input
                                                        className="h-9"
                                                        inputMode="decimal"
                                                        placeholder={t('+ / month')}
                                                        value={choice.monthly}
                                                        onChange={(e) => setChoice({ monthly: e.target.value })}
                                                    />
                                                    <button
                                                        type="button"
                                                        className="text-ink-500 hover:text-rose-600"
                                                        onClick={() =>
                                                            setOption(index, {
                                                                choices: option.choices.filter(
                                                                    (_, i) => i !== choiceIndex,
                                                                ),
                                                            })
                                                        }
                                                    >
                                                        ✕
                                                    </button>
                                                </div>
                                            );
                                        })}
                                        {option.kind === 'select' && (
                                            <button
                                                type="button"
                                                className="text-sm font-semibold text-brand-600"
                                                onClick={() =>
                                                    setOption(index, {
                                                        choices: [
                                                            ...option.choices,
                                                            { label: '', value: '', monthly: '0.00' },
                                                        ],
                                                    })
                                                }
                                            >
                                                + {t('Add choice')}
                                            </button>
                                        )}
                                    </div>
                                </div>
                            ))}
                            {Object.entries(errors)
                                .filter(([key]) => key.startsWith('options'))
                                .map(([key, message]) => (
                                    <p key={key} className="text-sm font-medium text-rose-600">
                                        {t.message(message)}
                                    </p>
                                ))}
                        </div>
                    </Card>

                    <Card>
                        <CardHeader
                            title={t('Order questions')}
                            description={t(
                                "Ask for what you need to deliver: a project brief, the site to work on, a licence holder's name. Answers appear on the service.",
                            )}
                            actions={
                                <Button
                                    type="button"
                                    variant="secondary"
                                    size="sm"
                                    onClick={() =>
                                        form.setData('custom_fields', [
                                            ...form.data.custom_fields,
                                            { label: '', kind: 'text', required: true, hint: '', choices: '' },
                                        ])
                                    }
                                >
                                    {t('Add question')}
                                </Button>
                            }
                        />
                        <div className="space-y-4 p-5">
                            {form.data.custom_fields.length === 0 && (
                                <p className="text-sm text-ink-500">{t('No questions.')}</p>
                            )}
                            {form.data.custom_fields.map((field, index) => (
                                <div key={index} className="space-y-3 rounded-xl border border-slate-200 p-4">
                                    <div className="grid gap-3 sm:grid-cols-[1fr_160px_auto]">
                                        <Input
                                            placeholder={t('Question, e.g. Website address')}
                                            value={field.label}
                                            onChange={(e) => setField(index, { label: e.target.value })}
                                        />
                                        <Select
                                            value={field.kind}
                                            onChange={(e) => setField(index, { kind: e.target.value })}
                                        >
                                            {FIELD_KINDS.map(([value, label]) => (
                                                <option key={value} value={value}>
                                                    {t(label)}
                                                </option>
                                            ))}
                                        </Select>
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="md"
                                            onClick={() =>
                                                form.setData(
                                                    'custom_fields',
                                                    form.data.custom_fields.filter((_, i) => i !== index),
                                                )
                                            }
                                        >
                                            {t('Remove')}
                                        </Button>
                                    </div>
                                    <Input
                                        placeholder={t('Help text (optional)')}
                                        value={field.hint}
                                        onChange={(e) => setField(index, { hint: e.target.value })}
                                    />
                                    {field.kind === 'select' && (
                                        <Textarea
                                            rows={3}
                                            placeholder={t('One choice per line')}
                                            value={field.choices}
                                            onChange={(e) => setField(index, { choices: e.target.value })}
                                        />
                                    )}
                                    <Checkbox
                                        label={field.kind === 'checkbox' ? t('Must be ticked') : t('Required')}
                                        checked={field.required}
                                        onChange={(value) => setField(index, { required: value })}
                                    />
                                </div>
                            ))}
                            {Object.entries(errors)
                                .filter(([key]) => key.startsWith('custom_fields'))
                                .map(([key, message]) => (
                                    <p key={key} className="text-sm font-medium text-rose-600">
                                        {t.message(message)}
                                    </p>
                                ))}
                        </div>
                    </Card>
                </div>

                <div className="space-y-6">
                    {!hosting && (
                        <Card>
                            <CardHeader title={t('Delivery')} />
                            <div className="space-y-4 p-5">
                                <Field
                                    label={t("When it's paid")}
                                    error={errors.delivery}
                                    hint={deliveryHint && t(deliveryHint)}
                                >
                                    <Select
                                        value={form.data.delivery}
                                        onChange={(e) => form.setData('delivery', e.target.value)}
                                    >
                                        {DELIVERIES.map((item) => (
                                            <option key={item.value} value={item.value}>
                                                {t(item.label)}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                {form.data.delivery === 'license' && (
                                    <Field
                                        label={t('Add licence keys')}
                                        hint={
                                            license_stock === 1
                                                ? t(
                                                      '1 unused key in the pool. One per line; duplicates are skipped. Keys are stored encrypted.',
                                                  )
                                                : t(
                                                      ':count unused keys in the pool. One per line; duplicates are skipped. Keys are stored encrypted.',
                                                      { count: license_stock },
                                                  )
                                        }
                                        error={errors.new_license_keys}
                                    >
                                        <Textarea
                                            rows={4}
                                            className="font-mono text-xs"
                                            placeholder="XXXX-XXXX-XXXX-XXXX"
                                            value={form.data.new_license_keys}
                                            onChange={(e) => form.setData('new_license_keys', e.target.value)}
                                        />
                                    </Field>
                                )}
                                <div>
                                    <p className="mb-1.5 text-sm font-medium text-ink-700">{t('Download')}</p>
                                    {downloadFile ? (
                                        <div className="flex items-center gap-3 rounded-xl border border-slate-200 p-2.5">
                                            <Thumb media={downloadFile} className="size-12 shrink-0 rounded-lg" />
                                            <div className="min-w-0 flex-1">
                                                <p className="truncate text-sm font-semibold">{downloadFile.name}</p>
                                                <p className="text-xs text-ink-500">
                                                    {formatBytes(downloadFile.size)}
                                                    {downloadFile.private
                                                        ? ` · ${t('private')}`
                                                        : ` · ${t('public file')}`}
                                                </p>
                                            </div>
                                            <button
                                                type="button"
                                                className="text-xs text-ink-500 hover:text-rose-600"
                                                onClick={() => {
                                                    setDownloadFile(null);
                                                    form.setData('download_media_id', null);
                                                }}
                                            >
                                                {t('Remove')}
                                            </button>
                                        </div>
                                    ) : (
                                        <div className="space-y-2">
                                            <Button
                                                type="button"
                                                variant="secondary"
                                                size="sm"
                                                onClick={() => setPickingDownload(true)}
                                            >
                                                {t('Choose or upload a file')}
                                            </Button>
                                            <Input
                                                placeholder={t('…or an external link: https://…')}
                                                value={form.data.download_url}
                                                onChange={(e) => form.setData('download_url', e.target.value)}
                                            />
                                        </div>
                                    )}
                                    <p className="mt-1 text-xs text-ink-500">
                                        {t(
                                            'Customers with an active service get a download button. Private files are served through a short-lived signed link.',
                                        )}
                                    </p>
                                    {(errors.download_url || errors.download_media_id) && (
                                        <p className="mt-1 text-sm font-medium text-rose-600">
                                            {t.message(errors.download_url || errors.download_media_id)}
                                        </p>
                                    )}
                                    <MediaPicker
                                        open={pickingDownload}
                                        onClose={() => setPickingDownload(false)}
                                        kinds={['private', 'files']}
                                        title={t('Choose the file customers download')}
                                        onSelect={(media) => {
                                            setDownloadFile(media);
                                            form.setData((data) => ({
                                                ...data,
                                                download_media_id: media.id,
                                                download_url: '',
                                            }));
                                        }}
                                    />
                                </div>
                                <Field
                                    group
                                    label={t('Instructions for the customer')}
                                    hint={t("Shown in the client area and the welcome email once it's active.")}
                                >
                                    <MarkdownEditor
                                        compact
                                        value={form.data.delivery_note}
                                        onChange={(value) => form.setData('delivery_note', value)}
                                    />
                                </Field>
                                <Checkbox
                                    label={t('Let customers order more than one')}
                                    description={t('Seats, hours or licences: the price is per unit.')}
                                    checked={form.data.allow_quantity}
                                    onChange={(value) => form.setData('allow_quantity', value)}
                                />
                                {form.data.allow_quantity && (
                                    <Field
                                        label={t('Most per order')}
                                        hint={t('Blank = 100')}
                                        error={errors.max_quantity}
                                    >
                                        <Input
                                            inputMode="numeric"
                                            value={form.data.max_quantity}
                                            onChange={(e) => form.setData('max_quantity', e.target.value)}
                                        />
                                    </Field>
                                )}
                            </div>
                        </Card>
                    )}
                    <Card>
                        <CardHeader title={hosting ? t('Provisioning') : t('Automation')} />
                        <div className="space-y-4 p-5">
                            <Field label={t('Module')}>
                                <Select
                                    value={form.data.module}
                                    onChange={(e) => form.setData('module', e.target.value)}
                                >
                                    {modules.map((module) => (
                                        <option key={module.id} value={module.id} disabled={!module.available}>
                                            {module.name}
                                            {module.available ? '' : ` (${t('coming soon')})`}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                            {form.data.module !== 'manual' && (
                                <>
                                    <Field label={t('Server')}>
                                        <Select
                                            value={form.data.server_id}
                                            onChange={(e) => form.setData('server_id', e.target.value)}
                                        >
                                            <option value="">{t('Choose…')}</option>
                                            {servers
                                                .filter((server) => server.module === form.data.module)
                                                .map((server) => (
                                                    <option key={server.id} value={server.id}>
                                                        {server.name}
                                                    </option>
                                                ))}
                                        </Select>
                                    </Field>
                                    <Field
                                        label={
                                            form.data.module === 'aeflow' ? t('Repository') : t('Package / plan name')
                                        }
                                        hint={
                                            form.data.module === 'aeflow'
                                                ? t(
                                                      "A public GitHub repository with a deploy.aeflow.json, such as https://github.com/cloudonex/hostbilling. Add #branch for a branch other than main. Custom fields named like the file's inputs answer them.",
                                                  )
                                                : t('The package name on the server (e.g. WHM package).')
                                        }
                                    >
                                        <Input
                                            placeholder={
                                                form.data.module === 'aeflow'
                                                    ? 'https://github.com/owner/app'
                                                    : undefined
                                            }
                                            value={form.data.module_package}
                                            onChange={(e) => form.setData('module_package', e.target.value)}
                                        />
                                    </Field>
                                    <Checkbox
                                        label={t('Set up automatically when paid')}
                                        checked={form.data.auto_setup}
                                        onChange={(value) => form.setData('auto_setup', value)}
                                    />
                                </>
                            )}
                            {hosting && (
                                <>
                                    <Checkbox
                                        label={t('Requires a domain')}
                                        checked={form.data.requires_domain}
                                        onChange={(value) => form.setData('requires_domain', value)}
                                    />
                                    <Checkbox
                                        label={t('Free domain on 12-month+ terms')}
                                        checked={form.data.free_domain}
                                        onChange={(value) => form.setData('free_domain', value)}
                                    />
                                </>
                            )}
                            <Checkbox
                                label={t('Hidden from the store')}
                                checked={form.data.hidden}
                                onChange={(value) => form.setData('hidden', value)}
                            />
                        </div>
                    </Card>
                    <Card className="p-5">
                        <Field
                            group
                            label={t('Welcome email text')}
                            hint={t('Added to the welcome email sent on activation.')}
                        >
                            <MarkdownEditor
                                compact
                                value={form.data.welcome_email}
                                onChange={(value) => form.setData('welcome_email', value)}
                            />
                        </Field>
                    </Card>
                    <Button type="submit" className="w-full" disabled={form.processing}>
                        {product ? t('Save product') : t('Create product')}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}
