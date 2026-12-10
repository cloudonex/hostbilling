import { Link, usePage } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';

import DemoNotice from '@/components/DemoNotice';
import Flash from '@/components/Flash';
import ImpersonationBanner from '@/components/ImpersonationBanner';
import Logo from '@/components/Logo';
import { cx } from '@/components/ui';
import LanguageSwitcher from '@/components/LanguageSwitcher';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

/** `label` and `title` are translation keys (mark them with tk()); they are translated when shown. */
/** `also` lists other sections of the panel the item covers. */
export type NavItem = {
    label: string;
    href: string;
    icon: ReactNode;
    exact?: boolean;
    also?: string[];
    /** A count beside the label, such as tickets waiting for a reply. */
    count?: number | null;
};
export type NavSection = { title?: string; items: NavItem[] };

export default function PanelLayout({
    sections,
    home,
    badge,
    search,
    children,
}: {
    sections: NavSection[];
    home: string;
    badge?: string;
    /** Shown in the header in place of the language switcher. */
    search?: ReactNode;
    children: ReactNode;
}) {
    const t = useT();
    const { app, auth } = usePage<SharedProps>().props;
    const { url } = usePage();
    const [open, setOpen] = useState(false);
    const path = url.split('?')[0];

    const under = (href: string) => path === href || path.startsWith(`${href}/`);
    const isActive = (item: NavItem) =>
        item.exact ? path === item.href : under(item.href) || (item.also ?? []).some(under);

    const nav = (
        <nav className="flex flex-col gap-6 px-3 py-4">
            {sections.map((section, index) => (
                <div key={index}>
                    {section.title && (
                        <p className="mb-1 px-3 text-xs font-semibold tracking-wider text-slate-400 uppercase">
                            {t(section.title)}
                        </p>
                    )}
                    <div className="flex flex-col gap-0.5">
                        {section.items.map((item) => (
                            <Link
                                key={item.href}
                                href={item.href}
                                onClick={() => setOpen(false)}
                                className={cx(
                                    'flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition',
                                    isActive(item) ? 'bg-brand-50 text-brand-700' : 'text-ink-700 hover:bg-slate-100',
                                )}
                            >
                                <span className={cx('size-5', isActive(item) ? 'text-brand-600' : 'text-slate-400')}>
                                    {item.icon}
                                </span>
                                {t(item.label)}
                                {!!item.count && (
                                    <span className="ms-auto rounded-full bg-brand-600 px-2 py-0.5 text-xs font-semibold text-white">
                                        {item.count}
                                    </span>
                                )}
                            </Link>
                        ))}
                    </div>
                </div>
            ))}
        </nav>
    );

    return (
        <div className="min-h-screen bg-slate-50">
            <aside className="fixed inset-y-0 start-0 z-30 hidden w-64 flex-col border-e border-slate-200 bg-white lg:flex">
                <div className="flex h-16 items-center gap-2 border-b border-slate-100 px-5">
                    <Logo name={app.name} href={home} />
                </div>
                {badge && (
                    <div className="px-6 pt-4 text-xs font-semibold tracking-wider text-brand-600 uppercase">
                        {badge}
                    </div>
                )}
                <div className="flex-1 overflow-y-auto">{nav}</div>
            </aside>

            {open && (
                <div className="fixed inset-0 z-40 lg:hidden">
                    <div className="absolute inset-0 bg-ink-900/40" onClick={() => setOpen(false)} />
                    <aside className="absolute inset-y-0 start-0 w-72 overflow-y-auto bg-white">{nav}</aside>
                </div>
            )}

            <div className="lg:ps-64">
                <ImpersonationBanner />
                <header className="sticky top-0 z-20 flex h-16 items-center justify-between gap-4 border-b border-slate-200 bg-white/90 px-4 backdrop-blur sm:px-8">
                    <button
                        type="button"
                        className="grid size-10 place-items-center rounded-lg hover:bg-slate-100 lg:hidden"
                        onClick={() => setOpen(true)}
                        aria-label={t('Menu')}
                    >
                        <svg viewBox="0 0 24 24" className="size-5" fill="none" stroke="currentColor" strokeWidth="2">
                            <path d="M4 7h16M4 12h16M4 17h16" strokeLinecap="round" />
                        </svg>
                    </button>
                    {search ?? (
                        <Link href="/" className="hidden text-sm font-medium text-ink-500 hover:text-ink-900 sm:block">
                            <span className="inline-block rtl:-scale-x-100">←</span> {t('Back to website')}
                        </Link>
                    )}
                    <div className="flex shrink-0 items-center gap-3">
                        {search ? (
                            <Link
                                href="/"
                                className="hidden text-sm font-medium text-ink-500 hover:text-ink-900 xl:block"
                            >
                                {t('View website')}
                            </Link>
                        ) : (
                            <LanguageSwitcher className="hidden sm:inline-flex" />
                        )}
                        <div className="hidden text-end md:block">
                            <p className="text-sm font-semibold">{auth.user?.name}</p>
                            <p className="text-xs text-ink-500">{auth.user?.email}</p>
                        </div>
                        <span className="grid size-9 place-items-center rounded-full bg-brand-100 text-sm font-bold text-brand-700">
                            {auth.user?.name.charAt(0).toUpperCase()}
                        </span>
                        <Link
                            href="/logout"
                            method="post"
                            as="button"
                            className="rounded-lg px-3 py-2 text-sm font-medium text-ink-500 hover:bg-slate-100 hover:text-ink-900"
                        >
                            {t('Log out')}
                        </Link>
                    </div>
                </header>
                <main className="mx-auto max-w-7xl px-4 py-8 sm:px-8">{children}</main>
            </div>
            <Flash />
            <DemoNotice />
        </div>
    );
}
