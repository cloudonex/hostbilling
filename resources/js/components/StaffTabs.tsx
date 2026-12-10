import { Link } from '@inertiajs/react';

import { cx } from '@/components/ui';
import { useT } from '@/lib/i18n';

/** Switches between the staff list and their roles. */
export default function StaffTabs({ current }: { current: 'staff' | 'roles' }) {
    const t = useT();
    const tabs = [
        { id: 'staff', label: t('Staff'), href: '/admin/staff' },
        { id: 'roles', label: t('Roles'), href: '/admin/roles' },
    ] as const;

    return (
        <nav aria-label={t('Staff & roles')} className="mb-6 flex gap-1 border-b border-slate-200">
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
