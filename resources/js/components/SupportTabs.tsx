import { Link } from '@inertiajs/react';

import { cx } from '@/components/ui';
import { useT } from '@/lib/i18n';

/** Switches between support departments and canned replies. */
export default function SupportTabs({ current }: { current: 'departments' | 'canned' }) {
    const t = useT();
    const tabs = [
        { id: 'departments', label: t('Departments'), href: '/admin/ticket-departments' },
        { id: 'canned', label: t('Canned replies'), href: '/admin/canned-replies' },
    ] as const;

    return (
        <nav aria-label={t('Departments & replies')} className="mb-6 flex gap-1 border-b border-slate-200">
            {tabs.map((tab) => (
                <Link
                    key={tab.id}
                    href={tab.href}
                    aria-current={tab.id === current ? 'page' : undefined}
                    className={cx(
                        '-mb-px border-b-2 px-4 py-2.5 text-sm font-semibold',
                        tab.id === current
                            ? 'border-brand-600 text-brand-700'
                            : 'border-transparent text-ink-500 hover:border-slate-300 hover:text-ink-900',
                    )}
                >
                    {tab.label}
                </Link>
            ))}
        </nav>
    );
}
