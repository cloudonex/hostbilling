import { Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { icons } from '@/components/icons';
import { cx } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

/** The signed-in person's name and avatar, opening a menu with their profile and Log out. */
export default function UserMenu({ profile }: { profile: string }) {
    const t = useT();
    const { auth } = usePage<SharedProps>().props;
    const [open, setOpen] = useState(false);
    const menu = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!open) return;
        const outside = (event: MouseEvent) => {
            if (!menu.current?.contains(event.target as Node)) setOpen(false);
        };
        const escape = (event: KeyboardEvent) => event.key === 'Escape' && setOpen(false);
        document.addEventListener('mousedown', outside);
        document.addEventListener('keydown', escape);
        return () => {
            document.removeEventListener('mousedown', outside);
            document.removeEventListener('keydown', escape);
        };
    }, [open]);

    if (!auth.user) return null;
    const item =
        'flex w-full items-center gap-3 rounded-lg px-3 py-2 text-start text-sm text-ink-700 hover:bg-slate-100 hover:text-ink-900';

    return (
        <div ref={menu} className="relative">
            <button
                type="button"
                onClick={() => setOpen(!open)}
                aria-haspopup="menu"
                aria-expanded={open}
                className={cx(
                    'flex items-center gap-3 rounded-xl py-1.5 ps-1.5 pe-2 transition-colors hover:bg-slate-100 md:ps-3',
                    open && 'bg-slate-100',
                )}
            >
                <span className="hidden text-end md:block">
                    <span className="block text-sm leading-5 font-semibold text-ink-900">{auth.user.name}</span>
                    <span className="block text-xs text-ink-500">{auth.user.email}</span>
                </span>
                <span className="grid size-9 place-items-center rounded-full bg-brand-100 text-sm font-bold text-brand-700">
                    {auth.user.name.charAt(0).toUpperCase()}
                </span>
                <svg
                    viewBox="0 0 20 20"
                    className={cx('size-4 text-ink-400 transition-transform', open && 'rotate-180')}
                    fill="currentColor"
                    aria-hidden
                >
                    <path d="M5.2 7.2a.75.75 0 0 1 1.06 0L10 10.94l3.74-3.74a.75.75 0 1 1 1.06 1.06l-4.27 4.27a.75.75 0 0 1-1.06 0L5.2 8.26a.75.75 0 0 1 0-1.06Z" />
                </svg>
            </button>
            {open && (
                <div
                    role="menu"
                    className="absolute end-0 top-full z-30 mt-2 w-60 rounded-xl border border-slate-200 bg-white p-1.5 shadow-lg"
                >
                    <div className="border-b border-slate-100 px-3 pt-1.5 pb-2.5 md:hidden">
                        <p className="truncate text-sm font-semibold text-ink-900">{auth.user.name}</p>
                        <p className="truncate text-xs text-ink-500">{auth.user.email}</p>
                    </div>
                    <Link href={profile} role="menuitem" className={item} onClick={() => setOpen(false)}>
                        <span className="size-4 text-ink-400 [&>svg]:size-4">{icons.user}</span>
                        {t('My profile')}
                    </Link>
                    <div className="my-1 border-t border-slate-100" />
                    <Link href="/logout" method="post" as="button" role="menuitem" className={item}>
                        <svg
                            viewBox="0 0 24 24"
                            className="size-4 text-ink-400 rtl:-scale-x-100"
                            fill="none"
                            stroke="currentColor"
                            strokeWidth="1.8"
                            strokeLinecap="round"
                            strokeLinejoin="round"
                            aria-hidden
                        >
                            <path d="M15 4h3a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2h-3M10 17l5-5-5-5M15 12H3" />
                        </svg>
                        {t('Log out')}
                    </Link>
                </div>
            )}
        </div>
    );
}
