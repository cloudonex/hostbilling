import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import DemoNotice from '@/components/DemoNotice';
import Flash from '@/components/Flash';
import Logo from '@/components/Logo';
import { cx } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

/** A single centred card on a quiet background, for signing in, registering and setup. */
export default function AuthLayout({
    title,
    description,
    badge,
    wide = false,
    children,
    footer,
}: {
    title: string;
    description: string;
    /** A small label above the title, such as "Administration". */
    badge?: string;
    /** For longer forms, such as registering. */
    wide?: boolean;
    children: ReactNode;
    footer?: ReactNode;
}) {
    const t = useT();
    const { app } = usePage<SharedProps>().props;

    return (
        <div className="flex min-h-screen flex-col items-center bg-slate-50 px-4 py-10 sm:py-16">
            <div className={cx('flex w-full flex-1 flex-col justify-center', wide ? 'max-w-lg' : 'max-w-sm')}>
                <div className="mb-8 flex justify-center">
                    <Logo name={app.name} />
                </div>
                <div className="rounded-2xl bg-white p-6 shadow-sm ring-1 ring-slate-200 sm:p-8">
                    <div className="mb-6 text-center">
                        {badge && (
                            <p className="mb-3 inline-flex rounded-full bg-slate-100 px-2.5 py-0.5 text-xs font-semibold tracking-wide text-ink-500 uppercase">
                                {badge}
                            </p>
                        )}
                        <h1 className="text-xl font-bold tracking-tight text-ink-900">{title}</h1>
                        <p className="mt-1.5 text-sm text-ink-500">{description}</p>
                    </div>
                    {children}
                </div>
                {footer && <p className="mt-6 text-center text-sm text-ink-500">{footer}</p>}
            </div>
            <Link href="/" className="mt-10 text-xs text-ink-500 hover:text-ink-900">
                <span className="inline-block rtl:-scale-x-100">←</span> {t('Back to :name', { name: app.name })}
            </Link>
            <Flash />
            <DemoNotice />
        </div>
    );
}
