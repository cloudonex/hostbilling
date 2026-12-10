import { Link, usePage } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';

import Flash from '@/components/Flash';
import LanguageSwitcher from '@/components/LanguageSwitcher';
import Logo from '@/components/Logo';
import { ButtonLink } from '@/components/ui';
import { useT } from '@/lib/i18n';
import { groupUrl, type NavProps, type SharedProps } from '@/types';

export default function SiteLayout({ children }: { children: ReactNode }) {
    const t = useT();
    const { app, auth, cart, nav, branding } = usePage<SharedProps & NavProps>().props;
    const socials = Object.entries(branding?.socials ?? {}).filter(([, url]) => url);
    const [open, setOpen] = useState(false);
    const portal = auth.user?.role === 'admin' ? '/admin' : '/client';

    return (
        <div className="flex min-h-screen flex-col bg-white">
            {branding?.announcement.text && (
                <div className="bg-brand-600 px-4 py-2 text-center text-sm font-medium text-white">
                    {branding.announcement.url ? (
                        <a href={branding.announcement.url} className="hover:underline">
                            {branding.announcement.text} <span className="inline-block rtl:-scale-x-100">→</span>
                        </a>
                    ) : (
                        branding.announcement.text
                    )}
                </div>
            )}
            <header className="sticky top-0 z-40 border-b border-slate-100 bg-white/90 backdrop-blur">
                <div className="mx-auto flex h-16 max-w-7xl items-center justify-between gap-6 px-4 sm:px-6">
                    <Logo name={app.name} />
                    <nav className="hidden items-center gap-1 lg:flex">
                        {nav.groups.map((group) => (
                            <Link
                                key={group.slug}
                                href={groupUrl(group)}
                                className="rounded-lg px-3 py-2 text-sm font-medium text-ink-700 hover:bg-slate-50 hover:text-ink-900"
                            >
                                {group.name}
                            </Link>
                        ))}
                        <Link
                            href="/domains"
                            className="rounded-lg px-3 py-2 text-sm font-medium text-ink-700 hover:bg-slate-50 hover:text-ink-900"
                        >
                            {t('Domains')}
                        </Link>
                        {nav.header.map((page) => (
                            <Link
                                key={page.slug}
                                href={`/${page.slug}`}
                                className="rounded-lg px-3 py-2 text-sm font-medium text-ink-700 hover:bg-slate-50 hover:text-ink-900"
                            >
                                {page.title}
                            </Link>
                        ))}
                    </nav>
                    <div className="flex items-center gap-2">
                        <LanguageSwitcher className="hidden md:inline-flex" />
                        {cart && (
                            <Link
                                href={`/cart/${cart}`}
                                className="grid size-10 place-items-center rounded-lg text-ink-700 hover:bg-slate-50"
                                aria-label={t('Cart')}
                            >
                                <svg
                                    viewBox="0 0 24 24"
                                    className="size-5"
                                    fill="none"
                                    stroke="currentColor"
                                    strokeWidth="1.8"
                                >
                                    <path
                                        d="M3 4h2l2.4 11.2a2 2 0 0 0 2 1.6h7.7a2 2 0 0 0 2-1.5L21 8H6"
                                        strokeLinecap="round"
                                        strokeLinejoin="round"
                                    />
                                    <circle cx="10" cy="20" r="1.2" />
                                    <circle cx="17" cy="20" r="1.2" />
                                </svg>
                            </Link>
                        )}
                        {auth.user ? (
                            <ButtonLink href={portal} variant="secondary" size="sm" className="hidden sm:inline-flex">
                                {auth.user.role === 'admin' ? t('Admin area') : t('Client area')}
                            </ButtonLink>
                        ) : (
                            <ButtonLink href="/login" variant="secondary" size="sm" className="hidden sm:inline-flex">
                                {t('Log in')}
                            </ButtonLink>
                        )}
                        <button
                            type="button"
                            className="grid size-10 place-items-center rounded-lg hover:bg-slate-50 lg:hidden"
                            onClick={() => setOpen(!open)}
                            aria-label={t('Menu')}
                        >
                            <svg
                                viewBox="0 0 24 24"
                                className="size-5"
                                fill="none"
                                stroke="currentColor"
                                strokeWidth="2"
                            >
                                <path d="M4 7h16M4 12h16M4 17h16" strokeLinecap="round" />
                            </svg>
                        </button>
                    </div>
                </div>
                {open && (
                    <div className="border-t border-slate-100 px-4 py-3 lg:hidden">
                        {nav.groups.map((group) => (
                            <Link
                                key={group.slug}
                                href={groupUrl(group)}
                                className="block rounded-lg px-3 py-2 text-sm font-medium"
                            >
                                {group.name}
                            </Link>
                        ))}
                        <Link href="/domains" className="block rounded-lg px-3 py-2 text-sm font-medium">
                            {t('Domains')}
                        </Link>
                        {nav.header.map((page) => (
                            <Link
                                key={page.slug}
                                href={`/${page.slug}`}
                                className="block rounded-lg px-3 py-2 text-sm font-medium"
                            >
                                {page.title}
                            </Link>
                        ))}
                        <Link
                            href={auth.user ? portal : '/login'}
                            className="block rounded-lg px-3 py-2 text-sm font-medium"
                        >
                            {auth.user ? t('My account') : t('Log in')}
                        </Link>
                    </div>
                )}
            </header>

            <main className="flex-1">{children}</main>

            <footer className="bg-ink-900 text-slate-300">
                <div className="mx-auto grid max-w-7xl gap-10 px-4 py-14 sm:px-6 md:grid-cols-4">
                    <div className="md:col-span-2">
                        <Logo name={app.name} light />
                        {branding?.tagline && (
                            <p className="mt-4 max-w-sm text-sm text-slate-400">{branding.tagline}</p>
                        )}
                        {socials.length > 0 && (
                            <div className="mt-5 flex flex-wrap gap-2">
                                {socials.map(([network, url]) => (
                                    <a
                                        key={network}
                                        href={url}
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        className="rounded-full bg-white/5 px-3 py-1 text-xs font-medium capitalize ring-1 ring-white/10 hover:bg-white/10 hover:text-white"
                                    >
                                        {network === 'x' ? 'X' : network}
                                    </a>
                                ))}
                            </div>
                        )}
                    </div>
                    <div>
                        <p className="text-sm font-semibold text-white">{t('Hosting')}</p>
                        <ul className="mt-3 space-y-2 text-sm">
                            {nav.groups.map((group) => (
                                <li key={group.slug}>
                                    <Link href={groupUrl(group)} className="hover:text-white">
                                        {group.name}
                                    </Link>
                                </li>
                            ))}
                            <li>
                                <Link href="/domains" className="hover:text-white">
                                    {t('Domain names')}
                                </Link>
                            </li>
                        </ul>
                    </div>
                    <div>
                        <p className="text-sm font-semibold text-white">{t('Company')}</p>
                        <ul className="mt-3 space-y-2 text-sm">
                            {nav.pages.map((page) => (
                                <li key={page.slug}>
                                    <Link href={`/${page.slug}`} className="hover:text-white">
                                        {page.title}
                                    </Link>
                                </li>
                            ))}
                            <li>
                                <Link href="/announcements" className="hover:text-white">
                                    {t('Announcements')}
                                </Link>
                            </li>
                        </ul>
                    </div>
                </div>
                <div className="flex flex-wrap items-center justify-center gap-4 border-t border-white/10 px-4 py-6 text-center text-xs text-slate-500">
                    <span>
                        © {new Date().getFullYear()} {app.name}. {t('All rights reserved.')}
                    </span>
                    <LanguageSwitcher dark className="md:hidden" />
                </div>
            </footer>
            <Flash />
        </div>
    );
}
