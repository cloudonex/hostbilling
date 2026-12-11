import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import DomainSearchBox from '@/components/DomainSearchBox';
import PlanGrid from '@/components/PlanGrid';
import MarkdownEditor from '@/components/MarkdownEditor';
import { Check, cx } from '@/components/ui';
import { cycleMonths, formatDate, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import { groupUrl, type ProductCard, type SharedProps } from '@/types';

import { type Block, type BlockContext, str } from './definitions';

type Item = Record<string, unknown>;

export function fromPrice(products: ProductCard[]): number | null {
    const perMonth = products.flatMap((product) =>
        product.prices.map((price) => Math.round(price.price / cycleMonths(price.cycle))),
    );
    return perMonth.length ? Math.min(...perMonth) : null;
}

/** Renders one page block. `onChange` turns the rich text block into an inline editor (used by the page editor). */
export default function BlockView({
    block,
    context,
    onChange,
}: {
    block: Block;
    context: BlockContext;
    onChange?: (data: Block['data']) => void;
}) {
    const t = useT();
    const features = usePage<Partial<SharedProps>>().props.features;
    const data = block.data;
    const items = (Array.isArray(data.items) ? data.items : []) as Item[];

    switch (block.type) {
        case 'hero':
            return <Hero data={data} context={context} />;
        case 'rich_text':
            return (
                <section className="px-4 py-12 sm:px-6">
                    <div className={cx('mx-auto', data.width === 'wide' ? 'max-w-5xl' : 'max-w-3xl')}>
                        {onChange ? (
                            <MarkdownEditor
                                bare
                                // Blocks saved before markdown hold only HTML; the editor converts them.
                                value={typeof data.markdown === 'string' ? data.markdown : str(data.html)}
                                onChange={(markdown) => onChange({ ...data, markdown })}
                                minHeight="4rem"
                            />
                        ) : (
                            <div className="rich-text" dangerouslySetInnerHTML={{ __html: str(data.html) }} />
                        )}
                    </div>
                </section>
            );
        case 'image_text':
            return (
                <section className="mx-auto grid max-w-7xl items-center gap-10 px-4 py-16 sm:px-6 md:grid-cols-2">
                    <div className={cx(data.image_side === 'left' && 'md:order-2')}>
                        <h2 className="text-3xl font-extrabold tracking-tight">{str(data.heading)}</h2>
                        <p className="mt-4 whitespace-pre-line text-ink-500">{str(data.text)}</p>
                        {str(data.button_label) && (
                            <div className="mt-6">
                                <CtaLink href={str(data.button_url)} variant="brand">
                                    {str(data.button_label)}
                                </CtaLink>
                            </div>
                        )}
                    </div>
                    <ImageOrPlaceholder src={str(data.image)} alt={str(data.heading)} className="aspect-[4/3]" />
                </section>
            );
        case 'image': {
            const width =
                data.width === 'full' ? 'max-w-none px-0' : data.width === 'narrow' ? 'max-w-3xl' : 'max-w-6xl';
            const image = (
                <ImageOrPlaceholder
                    src={str(data.image)}
                    alt={str(data.alt)}
                    className={data.width === 'full' ? 'rounded-none' : ''}
                />
            );
            return (
                <figure className={cx('mx-auto px-4 py-10 sm:px-6', width)}>
                    {str(data.link_url) ? <a href={str(data.link_url)}>{image}</a> : image}
                    {str(data.caption) && (
                        <figcaption className="mt-3 text-center text-sm text-ink-500">{str(data.caption)}</figcaption>
                    )}
                </figure>
            );
        }
        case 'plans': {
            const group = context?.groups.find((group) => group.slug === data.group) ?? context?.groups[0];
            const products = (context?.products ?? []).filter((product) => product.group_id === group?.id);
            return (
                <section className="mx-auto max-w-7xl px-4 py-16 sm:px-6">
                    <Heading heading={str(data.heading)} text={str(data.text)} />
                    {products.length > 0 ? (
                        <PlanGrid key={group?.slug} products={products} />
                    ) : (
                        <p className="text-center text-sm text-ink-500">
                            {t('No plans to show yet. Pick a product group with visible plans.')}
                        </p>
                    )}
                </section>
            );
        }
        case 'groups':
            return (
                <section className="mx-auto max-w-7xl px-4 py-20 sm:px-6">
                    <Heading heading={str(data.heading)} text={str(data.text)} />
                    <GroupCards context={context} />
                </section>
            );
        case 'domain_search':
            return (
                <section className="px-4 py-16 sm:px-6">
                    <div className="mx-auto max-w-4xl rounded-brand bg-brand-50 p-8 sm:p-12">
                        <Heading heading={str(data.heading)} text={str(data.text)} compact />
                        <DomainSearchBox large />
                        {data.show_tlds !== false && <TldPrices context={context} />}
                    </div>
                </section>
            );
        case 'features': {
            const columns =
                { '2': 'md:grid-cols-2', '3': 'md:grid-cols-3', '4': 'md:grid-cols-2 lg:grid-cols-4' }[
                    str(data.columns)
                ] ?? 'md:grid-cols-3';
            return (
                <section className={cx('py-16', data.style === 'tinted' && 'bg-slate-50')}>
                    <div className="mx-auto max-w-7xl px-4 sm:px-6">
                        <Heading heading={str(data.heading)} text={str(data.text)} />
                        <div className={cx('grid gap-6', columns)}>
                            {items.map((item, index) => (
                                <div
                                    key={index}
                                    className={cx(
                                        data.style === 'cards' && 'rounded-brand border border-slate-200 bg-white p-6',
                                    )}
                                >
                                    <span className="grid size-10 place-items-center rounded-brand bg-brand-50 text-brand-600">
                                        <Check className="size-5" />
                                    </span>
                                    <p className="mt-4 font-display text-lg font-bold">{str(item.title)}</p>
                                    <p className="mt-2 text-sm whitespace-pre-line text-ink-500">{str(item.text)}</p>
                                </div>
                            ))}
                        </div>
                    </div>
                </section>
            );
        }
        case 'testimonials':
            return (
                <section className="mx-auto max-w-7xl px-4 py-16 sm:px-6">
                    <Heading heading={str(data.heading)} />
                    <div className="grid gap-6 md:grid-cols-3">
                        {items.map((item, index) => (
                            <figure
                                key={index}
                                className="flex flex-col rounded-brand border border-slate-200 bg-white p-6"
                            >
                                <div className="flex gap-0.5 text-amber-400" aria-label={t('5 stars')}>
                                    {'★★★★★'}
                                </div>
                                <blockquote className="mt-3 flex-1 text-ink-700">“{str(item.quote)}”</blockquote>
                                <figcaption className="mt-5 text-sm">
                                    <span className="font-semibold">{str(item.name)}</span>
                                    {str(item.role) && <span className="block text-ink-500">{str(item.role)}</span>}
                                </figcaption>
                            </figure>
                        ))}
                    </div>
                </section>
            );
        case 'faq':
            return (
                <section className="mx-auto max-w-3xl px-4 py-16 sm:px-6">
                    <Heading heading={str(data.heading)} />
                    <div className="divide-y divide-slate-200 rounded-brand border border-slate-200 bg-white">
                        {items.map((item, index) => (
                            <details key={index} className="group px-5 py-4" open={onChange ? true : undefined}>
                                <summary className="flex cursor-pointer list-none items-center justify-between gap-4 font-semibold">
                                    {str(item.question)}
                                    <span className="text-brand-600 transition group-open:rotate-45">+</span>
                                </summary>
                                <p className="mt-3 text-sm whitespace-pre-line text-ink-500">{str(item.answer)}</p>
                            </details>
                        ))}
                    </div>
                    <script
                        type="application/ld+json"
                        dangerouslySetInnerHTML={{
                            __html: JSON.stringify({
                                '@context': 'https://schema.org',
                                '@type': 'FAQPage',
                                mainEntity: items.map((item) => ({
                                    '@type': 'Question',
                                    name: str(item.question),
                                    acceptedAnswer: { '@type': 'Answer', text: str(item.answer) },
                                })),
                            }).replace(/</g, '\\u003c'),
                        }}
                    />
                </section>
            );
        case 'cta': {
            const style =
                {
                    brand: 'bg-brand-600 text-white',
                    dark: 'bg-ink-900 text-white',
                    light: 'bg-brand-50 text-ink-900',
                }[str(data.style)] ?? 'bg-brand-600 text-white';
            return (
                <section className="px-4 py-12 sm:px-6">
                    <div
                        className={cx(
                            'mx-auto flex max-w-6xl flex-col items-start justify-between gap-6 rounded-brand p-8 sm:flex-row sm:items-center sm:p-12',
                            style,
                        )}
                    >
                        <div>
                            <h2 className="text-2xl font-extrabold tracking-tight sm:text-3xl">{str(data.heading)}</h2>
                            {str(data.text) && <p className="mt-2 opacity-80">{str(data.text)}</p>}
                        </div>
                        {str(data.button_label) && (
                            <CtaLink href={str(data.button_url)} variant={data.style === 'light' ? 'brand' : 'white'}>
                                {str(data.button_label)}
                            </CtaLink>
                        )}
                    </div>
                </section>
            );
        }
        case 'announcements': {
            const news = (context?.announcements ?? []).slice(0, Number(data.count) || 3);
            if (news.length === 0 && !onChange) return null;
            return (
                <section className="mx-auto max-w-7xl px-4 py-16 sm:px-6">
                    <div className="flex items-end justify-between">
                        <h2 className="text-2xl font-bold">{str(data.heading)}</h2>
                        {features?.announcements !== false && (
                            <Link href="/announcements" className="text-sm font-semibold text-brand-600">
                                {t('All announcements')} <span className="inline-block rtl:-scale-x-100">→</span>
                            </Link>
                        )}
                    </div>
                    <div className="mt-6 grid gap-6 md:grid-cols-3">
                        {news.map((item) => (
                            <Link
                                key={item.id}
                                href={`/announcements/${item.slug}`}
                                className="rounded-brand border border-slate-200 p-6 hover:border-brand-300"
                            >
                                <p className="text-xs font-medium text-ink-500">{formatDate(item.published_at)}</p>
                                <p className="mt-2 font-semibold">{item.title}</p>
                                <p className="mt-2 line-clamp-3 text-sm text-ink-500">{item.excerpt}</p>
                            </Link>
                        ))}
                        {news.length === 0 && (
                            <p className="text-sm text-ink-500">{t('No announcements published yet.')}</p>
                        )}
                    </div>
                </section>
            );
        }
        case 'spacer': {
            const size = { sm: 'py-4', md: 'py-10', lg: 'py-20' }[str(data.size)] ?? 'py-10';
            return (
                <div className={cx('mx-auto max-w-7xl px-4 sm:px-6', size)}>
                    {data.divider === true && <hr className="border-slate-200" />}
                </div>
            );
        }
        default:
            return null;
    }
}

function Hero({ data, context }: { data: Block['data']; context: BlockContext }) {
    const t = useT();
    const money = useMoney();
    const cheapest = data.show_price ? fromPrice(context?.products ?? []) : null;
    const dark = data.style !== 'light';
    const background =
        { dark: 'bg-ink-900', brand: 'bg-brand-700', light: 'bg-brand-50' }[str(data.style)] ?? 'bg-ink-900';
    const side = data.domain_search ? (
        <div
            className={cx(
                'rounded-brand p-6 ring-1 backdrop-blur',
                dark ? 'bg-white/5 ring-white/10' : 'bg-white ring-slate-200',
            )}
        >
            <p className={cx('mb-3 text-sm font-semibold', dark ? 'text-white' : 'text-ink-900')}>
                {t('Claim your domain')}
            </p>
            <DomainSearchBox large />
            <TldPrices context={context} dark={dark} />
        </div>
    ) : str(data.image) ? (
        <img src={str(data.image)} alt="" className="w-full rounded-brand shadow-2xl" />
    ) : null;

    return (
        <section className={cx('relative overflow-hidden', background)}>
            {data.style === 'dark' && (
                <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_top_right,var(--color-brand-600),transparent_55%)] opacity-60" />
            )}
            <div
                className={cx(
                    'relative mx-auto grid max-w-7xl items-center gap-12 px-4 py-20 sm:px-6 lg:py-28',
                    side ? 'lg:grid-cols-2' : 'text-center',
                )}
            >
                <div className={cx(!side && 'mx-auto max-w-3xl')}>
                    {str(data.eyebrow) && (
                        <span
                            className={cx(
                                'inline-flex items-center gap-2 rounded-full px-3 py-1 text-xs font-semibold ring-1',
                                dark
                                    ? 'bg-white/10 text-brand-100 ring-white/15'
                                    : 'bg-white text-brand-700 ring-brand-200',
                            )}
                        >
                            <span className="size-1.5 rounded-full bg-emerald-400" /> {str(data.eyebrow)}
                        </span>
                    )}
                    <h1
                        className={cx(
                            'mt-6 text-4xl font-extrabold tracking-tight whitespace-pre-line sm:text-6xl',
                            dark ? 'text-white' : 'text-ink-900',
                        )}
                    >
                        {str(data.heading)}
                    </h1>
                    {str(data.text) && (
                        <p
                            className={cx(
                                'mt-6 text-lg whitespace-pre-line',
                                dark ? 'text-slate-300' : 'text-ink-500',
                                side ? 'max-w-xl' : 'mx-auto max-w-2xl',
                            )}
                        >
                            {str(data.text)}
                        </p>
                    )}
                    <div className={cx('mt-8 flex flex-wrap items-center gap-4', !side && 'justify-center')}>
                        {str(data.primary_label) && (
                            <CtaLink
                                href={str(data.primary_url)}
                                variant={data.style === 'brand' ? 'white' : 'brand'}
                                large
                            >
                                {str(data.primary_label)}
                            </CtaLink>
                        )}
                        {str(data.secondary_label) && (
                            <CtaLink href={str(data.secondary_url)} variant={dark ? 'outline-light' : 'outline'} large>
                                {str(data.secondary_label)}
                            </CtaLink>
                        )}
                        {cheapest !== null && (
                            <p className={cx('text-sm', dark ? 'text-slate-300' : 'text-ink-500')}>
                                {t('From')}{' '}
                                <span className={cx('text-2xl font-bold', dark ? 'text-white' : 'text-ink-900')}>
                                    {money(cheapest)}
                                </span>
                                {t('/mo')}
                            </p>
                        )}
                    </div>
                </div>
                {side}
            </div>
        </section>
    );
}

function GroupCards({ context }: { context: BlockContext }) {
    const t = useT();
    const money = useMoney();
    const groups = context?.groups ?? [];

    return (
        <div className={cx('grid gap-6', groups.length >= 3 ? 'md:grid-cols-3' : 'md:grid-cols-2')}>
            {groups.map((group) => {
                const products = (context?.products ?? []).filter((product) => product.group_id === group.id);
                const from = fromPrice(products);
                return (
                    <Link
                        key={group.id}
                        href={groupUrl(group)}
                        className="group rounded-brand border border-slate-200 bg-white p-7 transition hover:-translate-y-1 hover:border-brand-300 hover:shadow-xl"
                    >
                        <div className="grid size-12 place-items-center rounded-brand bg-brand-50 text-brand-600">
                            <svg
                                viewBox="0 0 24 24"
                                className="size-6"
                                fill="none"
                                stroke="currentColor"
                                strokeWidth="1.8"
                            >
                                <rect x="3" y="4" width="18" height="7" rx="2" />
                                <rect x="3" y="13" width="18" height="7" rx="2" />
                            </svg>
                        </div>
                        <h3 className="mt-5 text-xl font-bold">{group.name}</h3>
                        <p className="mt-2 text-sm text-ink-500">{group.headline}</p>
                        {from !== null && (
                            <p className="mt-6 text-sm">
                                {t('From')} <span className="text-lg font-bold text-ink-900">{money(from)}</span>
                                {t('/mo')}
                            </p>
                        )}
                        <p className="mt-4 text-sm font-semibold text-brand-600 group-hover:text-brand-700">
                            {products.length === 1
                                ? t('See 1 plan')
                                : t('See :count plans', { count: products.length })}{' '}
                            <span className="inline-block rtl:-scale-x-100">→</span>
                        </p>
                    </Link>
                );
            })}
        </div>
    );
}

function TldPrices({ context, dark = false }: { context: BlockContext; dark?: boolean }) {
    const t = useT();
    const money = useMoney();
    const tlds = context?.tlds ?? [];
    if (tlds.length === 0) return null;

    return (
        <div className="mt-5 grid grid-cols-3 gap-3">
            {tlds.map((tld) => (
                <div
                    key={tld.id}
                    className={cx(
                        'rounded-brand p-3 text-center ring-1',
                        dark ? 'bg-white/5 ring-white/10' : 'bg-white ring-slate-200',
                    )}
                >
                    <p className={cx('font-display text-lg font-bold', dark ? 'text-white' : 'text-ink-900')}>
                        {tld.tld}
                    </p>
                    <p className={cx('text-xs', dark ? 'text-slate-300' : 'text-ink-500')}>
                        {money(tld.register_price)}
                        {t('/yr')}
                    </p>
                </div>
            ))}
        </div>
    );
}

function Heading({ heading, text, compact = false }: { heading: string; text?: string; compact?: boolean }) {
    if (!heading && !text) return null;

    return (
        <div className={cx('mx-auto max-w-2xl text-center', compact ? 'mb-6' : 'mb-12')}>
            {heading && <h2 className="text-3xl font-extrabold tracking-tight sm:text-4xl">{heading}</h2>}
            {text && <p className="mt-3 whitespace-pre-line text-ink-500">{text}</p>}
        </div>
    );
}

function CtaLink({
    href,
    variant,
    large = false,
    children,
}: {
    href: string;
    variant: 'brand' | 'white' | 'outline' | 'outline-light';
    large?: boolean;
    children: ReactNode;
}) {
    const className = cx(
        'inline-flex items-center rounded-brand font-bold transition',
        large ? 'h-12 px-7' : 'h-11 px-6 text-sm',
        {
            brand: 'bg-brand-600 text-white shadow-lg shadow-brand-600/25 hover:bg-brand-700',
            white: 'bg-white text-brand-700 hover:bg-brand-50',
            outline: 'text-ink-900 ring-1 ring-slate-300 hover:bg-white',
            'outline-light': 'text-white ring-1 ring-white/30 hover:bg-white/10',
        }[variant],
    );
    const external = /^(https?:|mailto:|tel:)/.test(href);

    return external ? (
        <a href={href} className={className}>
            {children}
        </a>
    ) : (
        <Link href={href || '#'} className={className}>
            {children}
        </Link>
    );
}

function ImageOrPlaceholder({ src, alt, className }: { src: string; alt: string; className?: string }) {
    const t = useT();

    return src ? (
        <img src={src} alt={alt} loading="lazy" className={cx('w-full rounded-brand object-cover', className)} />
    ) : (
        <div
            className={cx(
                'grid min-h-48 w-full place-items-center rounded-brand bg-slate-100 text-sm text-ink-500',
                className,
            )}
        >
            {t('No image chosen')}
        </div>
    );
}
