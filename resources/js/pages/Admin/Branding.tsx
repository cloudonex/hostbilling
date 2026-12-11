import { Head, useForm } from '@inertiajs/react';
import { type CSSProperties, type FormEvent, useEffect, useMemo, useState } from 'react';

import { Button, Card, CardHeader, Checkbox, Field, Input, PageHeader, Select, cx } from '@/components/ui';
import MediaPicker from '@/components/MediaPicker';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';
import type { Branding as BrandingProps } from '@/types';

type Stored = Omit<
    BrandingProps,
    'logo_url' | 'logo_dark_url' | 'favicon_url' | 'palette' | 'css' | 'fonts_url' | 'announcement'
> & {
    logo: string | null;
    logo_dark: string | null;
    favicon: string | null;
    announcement_text: string;
    announcement_url: string;
};

type ImageKey = 'logo' | 'logo_dark' | 'favicon';

/** Neutral, the default, comes first. */
const PRESETS = ['#0f172a', '#6420f5', '#2563eb', '#0891b2', '#059669', '#ea580c', '#e11d48'];

const SHADES: [number, number, number][] = [
    [50, 255, 0.94],
    [100, 255, 0.88],
    [200, 255, 0.75],
    [300, 255, 0.55],
    [400, 255, 0.32],
    [500, 255, 0.14],
    [700, 0, 0.15],
    [800, 0, 0.3],
    [900, 0, 0.45],
    [950, 0, 0.62],
];

/** Mirrors `support::branding::palette`, so the preview matches what the site will use. */
function palette(hex: string): Record<number, string> | null {
    if (!/^#[0-9a-f]{6}$/i.test(hex)) return null;
    const base = [1, 3, 5].map((index) => parseInt(hex.slice(index, index + 2), 16));
    const mix = (target: number, amount: number) =>
        '#' +
        base
            .map((value) =>
                Math.round(value + (target - value) * amount)
                    .toString(16)
                    .padStart(2, '0'),
            )
            .join('');
    const result: Record<number, string> = { 600: hex.toLowerCase() };
    for (const [shade, target, amount] of SHADES) result[shade] = mix(target, amount);
    return result;
}

function contrastWithWhite(hex: string): number {
    const [r, g, b] = [1, 3, 5].map((index) => {
        const value = parseInt(hex.slice(index, index + 2), 16) / 255;
        return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
    });
    return 1.05 / (0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05);
}

export default function Branding({
    saved: branding,
    company_name,
    fonts,
}: {
    saved: Stored;
    company_name: string;
    fonts: string[];
}) {
    const t = useT();
    const form = useForm({
        company_name,
        logo: null as File | null,
        logo_dark: null as File | null,
        favicon: null as File | null,
        picked_logo: '',
        picked_logo_dark: '',
        picked_favicon: '',
        remove: [] as ImageKey[],
        show_name: branding.show_name,
        primary_color: branding.primary_color,
        heading_font: branding.heading_font,
        body_font: branding.body_font,
        radius: branding.radius,
        tagline: branding.tagline,
        announcement_text: branding.announcement_text,
        announcement_url: branding.announcement_url,
        socials: branding.socials,
    });
    const colors = useMemo(() => palette(form.data.primary_color), [form.data.primary_color]);
    const contrast = colors ? contrastWithWhite(form.data.primary_color) : 0;

    useFontPreview(form.data.heading_font, form.data.body_font);

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/admin/branding', {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () =>
                form.setData({
                    ...form.data,
                    logo: null,
                    logo_dark: null,
                    favicon: null,
                    picked_logo: '',
                    picked_logo_dark: '',
                    picked_favicon: '',
                    remove: [],
                }),
        });
    }

    const [picking, setPicking] = useState<ImageKey | null>(null);
    const stored = (key: ImageKey) => {
        const picked = form.data[`picked_${key}`];
        if (picked) return picked;
        const value = branding[key];
        if (form.data.remove.includes(key) || !value) return null;
        return /^(\/|https?:\/\/)/.test(value) ? value : `/storage/${value}`;
    };
    /** One image slot changes: a new upload, a library pick, or removal. */
    const setSlot = (key: ImageKey, change: { file?: File; picked?: string; remove?: boolean }) =>
        form.setData({
            ...form.data,
            [key]: change.file ?? null,
            [`picked_${key}`]: change.picked ?? '',
            remove: change.remove
                ? [...form.data.remove.filter((item) => item !== key), key]
                : form.data.remove.filter((item) => item !== key),
        });
    const logo = usePreviewUrl(form.data.logo) ?? stored('logo');
    const logoDark = usePreviewUrl(form.data.logo_dark) ?? stored('logo_dark');
    const favicon = usePreviewUrl(form.data.favicon) ?? stored('favicon');
    const radius = { sharp: '0.25rem', rounded: '0.75rem', pill: '1.25rem' }[form.data.radius];
    const previewStyle = {
        ...(colors
            ? Object.fromEntries(Object.entries(colors).map(([shade, hex]) => [`--color-brand-${shade}`, hex]))
            : {}),
        '--radius-brand': radius,
        '--font-display': `'${form.data.heading_font}', sans-serif`,
        fontFamily: `'${form.data.body_font}', sans-serif`,
    } as CSSProperties;

    return (
        <AdminLayout>
            <Head title={t('Branding')} />
            <PageHeader
                title={t('Branding')}
                description={t('Your logo, colours and fonts across the storefront, client area and emails.')}
            />
            <form onSubmit={submit} className="grid gap-6 xl:grid-cols-[minmax(0,1fr)_26rem]">
                <div className="space-y-6">
                    <Card>
                        <CardHeader title={t('Identity')} />
                        <div className="grid gap-5 p-5 sm:grid-cols-2">
                            <Field label={t('Company name')} error={form.errors.company_name} className="sm:col-span-2">
                                <Input
                                    value={form.data.company_name}
                                    onChange={(event) => form.setData('company_name', event.target.value)}
                                />
                            </Field>
                            <ImageInput
                                label={t('Logo')}
                                hint={t('PNG, JPG or WebP up to 2 MB. Shown on light backgrounds.')}
                                preview={logo}
                                error={form.errors.logo}
                                onPick={(file) => setSlot('logo', { file })}
                                onLibrary={() => setPicking('logo')}
                                onRemove={() => setSlot('logo', { remove: true })}
                            />
                            <ImageInput
                                label={t('Logo for dark backgrounds')}
                                hint={t('Used in the footer. Falls back to the main logo.')}
                                preview={logoDark}
                                dark
                                error={form.errors.logo_dark}
                                onPick={(file) => setSlot('logo_dark', { file })}
                                onLibrary={() => setPicking('logo_dark')}
                                onRemove={() => setSlot('logo_dark', { remove: true })}
                            />
                            <ImageInput
                                label={t('Favicon')}
                                hint={t('Square PNG, at least 64×64 pixels.')}
                                preview={favicon}
                                square
                                error={form.errors.favicon}
                                onPick={(file) => setSlot('favicon', { file })}
                                onLibrary={() => setPicking('favicon')}
                                onRemove={() => setSlot('favicon', { remove: true })}
                            />
                            <div className="self-center">
                                <Checkbox
                                    label={t('Show company name next to the logo')}
                                    description={t('Turn off if your logo already contains the name.')}
                                    checked={form.data.show_name}
                                    onChange={(value) => form.setData('show_name', value)}
                                />
                            </div>
                        </div>
                    </Card>

                    <Card>
                        <CardHeader title={t('Colour and type')} />
                        <div className="space-y-5 p-5">
                            <Field
                                label={t('Brand colour')}
                                error={form.errors.primary_color}
                                hint={t(
                                    'Used for buttons, links and highlights. Lighter and darker shades are generated for you.',
                                )}
                            >
                                <div className="flex flex-wrap items-center gap-3">
                                    <input
                                        type="color"
                                        value={colors ? form.data.primary_color : PRESETS[0]}
                                        onChange={(event) => form.setData('primary_color', event.target.value)}
                                        className="h-10 w-14 cursor-pointer rounded-lg border border-slate-300 bg-white p-1"
                                    />
                                    <Input
                                        value={form.data.primary_color}
                                        onChange={(event) => form.setData('primary_color', event.target.value.trim())}
                                        className="w-32 font-mono"
                                    />
                                    <div className="flex gap-1.5">
                                        {PRESETS.map((preset) => (
                                            <button
                                                key={preset}
                                                type="button"
                                                aria-label={t('Use :color', { color: preset })}
                                                onClick={() => form.setData('primary_color', preset)}
                                                className={cx(
                                                    'size-7 rounded-full ring-2 ring-offset-2',
                                                    form.data.primary_color === preset
                                                        ? 'ring-ink-900'
                                                        : 'ring-transparent',
                                                )}
                                                style={{ background: preset }}
                                            />
                                        ))}
                                    </div>
                                </div>
                            </Field>
                            {colors && (
                                <div>
                                    <div className="flex overflow-hidden rounded-lg ring-1 ring-slate-200">
                                        {Object.entries(colors).map(([shade, hex]) => (
                                            <div
                                                key={shade}
                                                className="h-10 flex-1"
                                                style={{ background: hex }}
                                                title={`${shade}: ${hex}`}
                                            />
                                        ))}
                                    </div>
                                    {contrast < 4.5 && (
                                        <p className="mt-2 text-xs text-amber-700">
                                            {t(
                                                'White text on this colour has a contrast of :ratio:1. Aim for at least 4.5:1 so buttons stay readable; try a darker shade.',
                                                { ratio: contrast.toFixed(1) },
                                            )}
                                        </p>
                                    )}
                                </div>
                            )}
                            <div className="grid gap-5 sm:grid-cols-3">
                                <Field label={t('Heading font')} error={form.errors.heading_font}>
                                    <Select
                                        value={form.data.heading_font}
                                        onChange={(event) => form.setData('heading_font', event.target.value)}
                                    >
                                        {fonts.map((font) => (
                                            <option key={font}>{font}</option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field label={t('Body font')} error={form.errors.body_font}>
                                    <Select
                                        value={form.data.body_font}
                                        onChange={(event) => form.setData('body_font', event.target.value)}
                                    >
                                        {fonts.map((font) => (
                                            <option key={font}>{font}</option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field label={t('Corners')}>
                                    <Select
                                        value={form.data.radius}
                                        onChange={(event) =>
                                            form.setData('radius', event.target.value as Stored['radius'])
                                        }
                                    >
                                        <option value="sharp">{t('Sharp')}</option>
                                        <option value="rounded">{t('Rounded')}</option>
                                        <option value="pill">{t('Extra round')}</option>
                                    </Select>
                                </Field>
                            </div>
                        </div>
                    </Card>

                    <Card>
                        <CardHeader title={t('Site details')} />
                        <div className="grid gap-5 p-5 sm:grid-cols-2">
                            <Field label={t('Footer tagline')} error={form.errors.tagline} className="sm:col-span-2">
                                <Input
                                    value={form.data.tagline}
                                    onChange={(event) => form.setData('tagline', event.target.value)}
                                />
                            </Field>
                            <Field
                                label={t('Announcement bar')}
                                hint={t('A strip above the header. Leave blank to hide it.')}
                                error={form.errors.announcement_text}
                            >
                                <Input
                                    value={form.data.announcement_text}
                                    placeholder={t('Black Friday: 70% off all hosting')}
                                    onChange={(event) => form.setData('announcement_text', event.target.value)}
                                />
                            </Field>
                            <Field label={t('Announcement link')} error={form.errors.announcement_url}>
                                <Input
                                    value={form.data.announcement_url}
                                    placeholder="/hosting/shared-hosting"
                                    onChange={(event) => form.setData('announcement_url', event.target.value)}
                                />
                            </Field>
                            {(['facebook', 'x', 'instagram', 'linkedin', 'youtube'] as const).map((network) => (
                                <Field
                                    key={network}
                                    label={
                                        network === 'x' ? 'X (Twitter)' : network[0].toUpperCase() + network.slice(1)
                                    }
                                >
                                    <Input
                                        value={form.data.socials[network]}
                                        placeholder="https://"
                                        onChange={(event) =>
                                            form.setData('socials', {
                                                ...form.data.socials,
                                                [network]: event.target.value,
                                            })
                                        }
                                    />
                                </Field>
                            ))}
                        </div>
                    </Card>
                </div>

                <div className="space-y-4 xl:sticky xl:top-6 xl:self-start">
                    <Card className="overflow-hidden">
                        <CardHeader title={t('Preview')} />
                        <div style={previewStyle} className="bg-white">
                            {form.data.announcement_text && (
                                <div className="bg-brand-600 px-3 py-1.5 text-center text-xs font-medium text-white">
                                    {form.data.announcement_text}
                                </div>
                            )}
                            <div className="flex items-center justify-between border-b border-slate-100 px-4 py-3">
                                <BrandMark name={form.data.company_name} logo={logo} showName={form.data.show_name} />
                                <span className="rounded-brand bg-brand-600 px-3 py-1.5 text-xs font-semibold text-white">
                                    {t('Get started')}
                                </span>
                            </div>
                            <div className="bg-brand-50 px-5 py-8">
                                <p className="font-display text-2xl leading-tight font-extrabold text-ink-900">
                                    {t('Hosting that makes your website fly.')}
                                </p>
                                <p className="mt-2 text-sm text-ink-500">
                                    {t('Fast NVMe hosting with free SSL and expert support.')}
                                </p>
                                <div className="mt-4 flex gap-2">
                                    <span className="rounded-brand bg-brand-600 px-4 py-2 text-sm font-bold text-white">
                                        {t('View plans')}
                                    </span>
                                    <span className="rounded-brand px-4 py-2 text-sm font-bold text-brand-700 ring-1 ring-brand-200">
                                        {t('Learn more')}
                                    </span>
                                </div>
                            </div>
                            <div className="bg-ink-900 px-4 py-4">
                                <BrandMark
                                    name={form.data.company_name}
                                    logo={logoDark ?? logo}
                                    showName={form.data.show_name}
                                    light
                                />
                                <p className="mt-2 text-xs text-slate-400">{form.data.tagline}</p>
                            </div>
                        </div>
                    </Card>
                    {Object.keys(form.errors).length > 0 && (
                        <div className="rounded-lg bg-rose-50 px-4 py-3 text-sm text-rose-700">
                            {t("Branding wasn't saved.")} {t.message(Object.values(form.errors)[0])}
                        </div>
                    )}
                    <div className="flex items-center justify-end gap-3">
                        {form.isDirty && <span className="text-xs text-amber-600">{t('Unsaved changes')}</span>}
                        <Button type="submit" disabled={form.processing}>
                            {form.processing ? t('Saving…') : t('Save branding')}
                        </Button>
                    </div>
                </div>
            </form>
            <MediaPicker
                open={picking !== null}
                onClose={() => setPicking(null)}
                onSelect={(media) => picking && setSlot(picking, { picked: media.url })}
            />
        </AdminLayout>
    );
}

function BrandMark({
    name,
    logo,
    showName,
    light = false,
}: {
    name: string;
    logo: string | null;
    showName: boolean;
    light?: boolean;
}) {
    return (
        <span className="flex items-center gap-2">
            {logo ? (
                <img src={logo} alt="" className="h-7 w-auto max-w-32 object-contain" />
            ) : (
                <span className="size-7 rounded-brand bg-brand-600" />
            )}
            {(showName || !logo) && (
                <span className={cx('font-display text-sm font-bold', light ? 'text-white' : 'text-ink-900')}>
                    {name}
                </span>
            )}
        </span>
    );
}

function ImageInput({
    label,
    hint,
    preview,
    error,
    dark = false,
    square = false,
    onPick,
    onLibrary,
    onRemove,
}: {
    label: string;
    hint: string;
    preview: string | null;
    error?: string;
    dark?: boolean;
    square?: boolean;
    onPick: (file: File) => void;
    onLibrary: () => void;
    onRemove: () => void;
}) {
    const t = useT();

    return (
        <div>
            <p className="mb-1.5 text-sm font-medium text-ink-700">{label}</p>
            <div className="flex items-center gap-4">
                <div
                    className={cx(
                        'grid h-16 shrink-0 place-items-center overflow-hidden rounded-lg border border-slate-200 p-2',
                        square ? 'w-16' : 'w-40',
                        dark ? 'bg-ink-900' : 'bg-slate-50',
                    )}
                >
                    {preview ? (
                        <img src={preview} alt="" className="max-h-full max-w-full object-contain" />
                    ) : (
                        <span className="text-xs text-ink-500">{t('None')}</span>
                    )}
                </div>
                <div className="flex flex-col items-start gap-1">
                    <label className="cursor-pointer text-sm font-semibold text-brand-600 hover:text-brand-700">
                        {preview ? t('Replace') : t('Upload')}
                        <input
                            type="file"
                            accept="image/png,image/jpeg,image/webp,image/gif"
                            className="sr-only"
                            onChange={(event) => {
                                const file = event.target.files?.[0];
                                if (file) onPick(file);
                                event.target.value = '';
                            }}
                        />
                    </label>
                    <button
                        type="button"
                        onClick={onLibrary}
                        className="text-xs font-medium text-ink-500 hover:text-brand-700"
                    >
                        {t('Choose from library')}
                    </button>
                    {preview && (
                        <button type="button" onClick={onRemove} className="text-xs text-ink-500 hover:text-rose-600">
                            {t('Remove')}
                        </button>
                    )}
                </div>
            </div>
            {error ? (
                <p className="mt-1 text-xs font-medium text-rose-600">{t.message(error)}</p>
            ) : (
                <p className="mt-1 text-xs text-ink-500">{hint}</p>
            )}
        </div>
    );
}

function usePreviewUrl(file: File | null): string | null {
    const [url, setUrl] = useState<string | null>(null);

    useEffect(() => {
        if (!file) {
            setUrl(null);
            return;
        }
        const objectUrl = URL.createObjectURL(file);
        setUrl(objectUrl);
        return () => URL.revokeObjectURL(objectUrl);
    }, [file]);

    return url;
}

/** Loads the chosen fonts so the preview shows them before saving. */
function useFontPreview(heading: string, body: string) {
    useEffect(() => {
        const families = [...new Set([heading, body])]
            .map((font) => `${font.toLowerCase().replace(/ /g, '-')}:400,600,700,800`)
            .join('|');
        const link = document.createElement('link');
        link.rel = 'stylesheet';
        link.href = `https://fonts.bunny.net/css?family=${families}`;
        document.head.appendChild(link);
        return () => link.remove();
    }, [heading, body]);
}
