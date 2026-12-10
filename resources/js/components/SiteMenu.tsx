import { Link } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';

import { cx } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { MenuLink } from '@/types';

/** A menu link: site paths navigate in place; other addresses, and new-tab links, are plain links. */
export function MenuAnchor({
    link,
    className,
    children,
}: {
    link: MenuLink;
    className?: string;
    children?: ReactNode;
}) {
    const url = link.url ?? '#';
    const internal = url.startsWith('/') && !url.startsWith('//') && !link.new_tab;

    return internal ? (
        <Link href={url} className={className}>
            {children ?? link.label}
        </Link>
    ) : (
        <a href={url} className={className} {...(link.new_tab ? { target: '_blank', rel: 'noopener noreferrer' } : {})}>
            {children ?? link.label}
        </a>
    );
}

const TOP = 'rounded-lg px-3 py-2 text-sm font-medium text-ink-700 hover:bg-slate-50 hover:text-ink-900';

/** The header menu on wide screens; items with submenu items open a dropdown. */
export function HeaderMenu({ links }: { links: MenuLink[] }) {
    return (
        <nav className="hidden items-center gap-1 lg:flex">
            {links.map((link, index) =>
                link.children.length > 0 ? (
                    <Dropdown key={index} link={link} />
                ) : (
                    <MenuAnchor key={index} link={link} className={TOP} />
                ),
            )}
        </nav>
    );
}

function Dropdown({ link }: { link: MenuLink }) {
    const t = useT();
    const [open, setOpen] = useState(false);
    const chevron = (
        <svg
            viewBox="0 0 24 24"
            className={cx('size-3.5 transition', open && 'rotate-180')}
            fill="none"
            stroke="currentColor"
            strokeWidth="2.2"
            aria-hidden
        >
            <path d="m6 9 6 6 6-6" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
    );

    return (
        <div
            className="relative"
            onMouseEnter={() => setOpen(true)}
            onMouseLeave={() => setOpen(false)}
            onKeyDown={(event) => event.key === 'Escape' && setOpen(false)}
            onBlur={(event) => {
                if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setOpen(false);
            }}
        >
            {link.url ? (
                <span className="flex items-center">
                    <MenuAnchor link={link} className={cx(TOP, 'pe-1')} />
                    <button
                        type="button"
                        aria-expanded={open}
                        aria-label={t('Show the :menu menu', { menu: link.label })}
                        onClick={() => setOpen(!open)}
                        className="grid size-7 place-items-center rounded-md text-ink-500 hover:bg-slate-50 hover:text-ink-900"
                    >
                        {chevron}
                    </button>
                </span>
            ) : (
                <button
                    type="button"
                    aria-expanded={open}
                    onClick={() => setOpen(!open)}
                    className={cx(TOP, 'inline-flex items-center gap-1')}
                >
                    {link.label}
                    {chevron}
                </button>
            )}
            {open && (
                <div className="absolute start-0 top-full z-50 pt-2">
                    <div className="min-w-56 rounded-xl bg-white p-1.5 shadow-lg ring-1 shadow-ink-900/5 ring-slate-200">
                        {link.children.map((child, index) => (
                            <MenuAnchor
                                key={index}
                                link={child}
                                className="block rounded-lg px-3 py-2 text-sm font-medium whitespace-nowrap text-ink-700 hover:bg-slate-50 hover:text-ink-900"
                            />
                        ))}
                    </div>
                </div>
            )}
        </div>
    );
}

/** The header menu in the mobile drawer: submenu items are listed under their parent. */
export function MobileMenu({ links }: { links: MenuLink[] }) {
    return (
        <>
            {links.map((link, index) => (
                <div key={index}>
                    {link.url ? (
                        <MenuAnchor link={link} className="block rounded-lg px-3 py-2 text-sm font-medium" />
                    ) : (
                        <p className="px-3 pt-3 pb-1 text-xs font-semibold tracking-wide text-ink-500 uppercase">
                            {link.label}
                        </p>
                    )}
                    {link.children.map((child, childIndex) => (
                        <MenuAnchor
                            key={childIndex}
                            link={child}
                            className="block rounded-lg py-2 ps-6 pe-3 text-sm text-ink-700"
                        />
                    ))}
                </div>
            ))}
        </>
    );
}

/** The footer menu: each top-level item is a column of its submenu links. */
export function FooterMenu({ links }: { links: MenuLink[] }) {
    return (
        <>
            {links.map((column, index) => (
                <div key={index}>
                    {column.url ? (
                        <MenuAnchor link={column} className="text-sm font-semibold text-white hover:underline" />
                    ) : (
                        <p className="text-sm font-semibold text-white">{column.label}</p>
                    )}
                    {column.children.length > 0 && (
                        <ul className="mt-3 space-y-2 text-sm">
                            {column.children.map((link, linkIndex) => (
                                <li key={linkIndex}>
                                    <MenuAnchor link={link} className="hover:text-white" />
                                </li>
                            ))}
                        </ul>
                    )}
                </div>
            ))}
        </>
    );
}
