import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import HelpSearch from '@/components/HelpSearch';
import { ButtonLink } from '@/components/ui';
import SiteLayout from '@/layouts/SiteLayout';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

export type Crumb = { label: string; href?: string };

/** Help centre pages below the front page: a search bar and breadcrumbs above, a way to reach us below. */
export default function HelpLayout({
    crumbs,
    search = '',
    children,
}: {
    crumbs: Crumb[];
    search?: string;
    children: ReactNode;
}) {
    const t = useT();
    const trail: Crumb[] = [{ label: t('Help centre'), href: '/help' }, ...crumbs];

    return (
        <SiteLayout>
            <div className="border-b border-slate-100 bg-slate-50/70">
                <div className="mx-auto flex max-w-6xl flex-col gap-4 px-4 py-5 sm:px-6 md:flex-row md:items-center md:justify-between">
                    <nav aria-label={t('Breadcrumbs')} className="text-sm">
                        <ol className="flex flex-wrap items-center gap-1.5 text-ink-500">
                            {trail.map((crumb, index) => (
                                <li key={index} className="flex items-center gap-1.5">
                                    {index > 0 && (
                                        <span aria-hidden className="text-slate-300 rtl:-scale-x-100">
                                            ›
                                        </span>
                                    )}
                                    {crumb.href ? (
                                        <Link href={crumb.href} className="hover:text-brand-600">
                                            {crumb.label}
                                        </Link>
                                    ) : (
                                        <span aria-current="page" className="font-medium text-ink-900">
                                            {crumb.label}
                                        </span>
                                    )}
                                </li>
                            ))}
                        </ol>
                    </nav>
                    <div className="w-full md:w-96">
                        <HelpSearch initial={search} />
                    </div>
                </div>
            </div>
            {children}
            <StillNeedHelp />
        </SiteLayout>
    );
}

/** The way out of self-service: a ticket. */
export function StillNeedHelp() {
    const t = useT();
    const { features } = usePage<SharedProps>().props;

    return (
        <section className="border-t border-slate-100 bg-slate-50/70">
            <div className="mx-auto flex max-w-6xl flex-col items-center gap-4 px-4 py-12 text-center sm:px-6">
                <h2 className="text-xl font-bold tracking-tight">{t('Can’t find what you’re looking for?')}</h2>
                <p className="max-w-md text-sm text-ink-500">
                    {t('Our support team is happy to help. Open a ticket and we’ll get back to you.')}
                </p>
                {features.tickets && <ButtonLink href="/client/tickets/create">{t('Open a ticket')}</ButtonLink>}
            </div>
        </section>
    );
}
