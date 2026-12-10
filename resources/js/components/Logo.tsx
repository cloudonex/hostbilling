import { Link, usePage } from '@inertiajs/react';

import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

/** The company's uploaded logo, or a generated mark in the brand colour. */
export default function Logo({ name, href = '/', light = false }: { name: string; href?: string; light?: boolean }) {
    const t = useT();
    const { branding } = usePage<SharedProps>().props;
    const image = light ? (branding?.logo_dark_url ?? branding?.logo_url) : branding?.logo_url;
    const showName = !image || branding?.show_name !== false;

    return (
        <Link href={href} className="flex items-center gap-2.5" aria-label={t(':name home', { name })}>
            {image ? (
                <img src={image} alt={showName ? '' : name} className="h-9 w-auto max-w-44 object-contain" />
            ) : (
                <span className="grid size-9 place-items-center rounded-brand bg-linear-to-br from-brand-500 to-brand-700 text-white shadow-md shadow-brand-600/30">
                    <svg viewBox="0 0 24 24" className="size-5" fill="none" stroke="currentColor" strokeWidth="2">
                        <path
                            d="M7 18a4.5 4.5 0 0 1-.4-8.98A6 6 0 0 1 18.2 8.6 4.7 4.7 0 0 1 17.5 18H7Z"
                            strokeLinejoin="round"
                        />
                    </svg>
                </span>
            )}
            {showName && (
                <span
                    className={
                        light
                            ? 'font-display text-lg font-bold text-white'
                            : 'font-display text-lg font-bold text-ink-900'
                    }
                >
                    {name}
                </span>
            )}
        </Link>
    );
}
