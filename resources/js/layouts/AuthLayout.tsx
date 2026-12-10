import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import DemoNotice from '@/components/DemoNotice';
import Flash from '@/components/Flash';
import Logo from '@/components/Logo';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

export default function AuthLayout({
    title,
    description,
    children,
    footer,
}: {
    title: string;
    description: string;
    children: ReactNode;
    footer?: ReactNode;
}) {
    const t = useT();
    const { app } = usePage<SharedProps>().props;

    return (
        <div className="grid min-h-screen lg:grid-cols-2">
            <div className="flex flex-col px-6 py-8 sm:px-12">
                <Logo name={app.name} />
                <div className="mx-auto flex w-full max-w-sm flex-1 flex-col justify-center py-12">
                    <h1 className="text-3xl font-extrabold tracking-tight">{title}</h1>
                    <p className="mt-2 text-sm text-ink-500">{description}</p>
                    <div className="mt-8">{children}</div>
                    {footer && <p className="mt-8 text-center text-sm text-ink-500">{footer}</p>}
                </div>
                <Link href="/" className="text-xs text-ink-500 hover:text-ink-900">
                    <span className="inline-block rtl:-scale-x-100">←</span> {t('Back to :name', { name: app.name })}
                </Link>
            </div>
            <div className="relative hidden overflow-hidden bg-ink-900 lg:block">
                <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_bottom_left,var(--color-brand-600),transparent_60%)]" />
                <div className="relative flex h-full flex-col justify-end p-14 text-white">
                    <p className="max-w-md text-3xl font-bold leading-tight">
                        {t('Everything for your hosting in one place.')}
                    </p>
                    <p className="mt-4 max-w-md text-slate-300">
                        {t(
                            'Manage services, renew domains, pay invoices and get your login details — all from your client area.',
                        )}
                    </p>
                </div>
            </div>
            <Flash />
            <DemoNotice />
        </div>
    );
}
