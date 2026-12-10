import { Link } from '@inertiajs/react';

import { cx } from '@/components/ui';
import { useT } from '@/lib/i18n';

/** Switches between help centre articles and its categories. */
export default function HelpTabs({ current }: { current: 'articles' | 'structure' }) {
    const t = useT();
    const tabs = [
        { id: 'articles', label: t('Articles'), href: '/admin/help-articles' },
        { id: 'structure', label: t('Categories & sections'), href: '/admin/help-categories' },
    ] as const;

    return (
        <nav aria-label={t('Help centre')} className="mb-6 flex gap-1 border-b border-slate-200">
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

/** Share of votes that said an article helped, or a dash before anyone voted. */
export function helpfulShare(helpful: number, notHelpful: number) {
    const total = helpful + notHelpful;
    return total === 0 ? '—' : `${Math.round((helpful / total) * 100)}%`;
}
