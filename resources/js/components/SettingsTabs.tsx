import { Link } from '@inertiajs/react';

import { cx } from '@/components/ui';
import { useCan } from '@/lib/access';
import { tk, useT } from '@/lib/i18n';

export const SETTINGS_TABS = [
    { id: 'general', label: tk('General') },
    { id: 'features', label: tk('Features') },
    { id: 'billing', label: tk('Billing') },
    { id: 'tax', label: tk('Tax') },
    { id: 'payments', label: tk('Payments') },
    { id: 'affiliates', label: tk('Affiliates') },
    { id: 'domains', label: tk('Domains') },
    { id: 'languages', label: tk('Languages') },
    { id: 'code', label: tk('Custom code') },
] as const;

export type SettingsTab = (typeof SETTINGS_TABS)[number]['id'];

/** Tabs with a page and form of their own. */
const OWN_PAGES: Partial<Record<SettingsTab, string>> = {
    features: '/admin/settings/features',
    tax: '/admin/settings/tax',
    languages: '/admin/settings/localisation',
    code: '/admin/settings/custom-code',
};

/** Tabs only administrators may open. */
const ADMINISTRATOR_ONLY: SettingsTab[] = ['code'];

/**
 * The settings tabs. Tax and Languages have pages and forms of their own, so they are always links; the other tabs share one
 * form on /admin/settings and switch in place there through `onSelect`, keeping unsaved edits on other tabs.
 */
export default function SettingsTabs({
    current,
    onSelect,
    flagged = [],
}: {
    current: SettingsTab;
    onSelect?: (tab: SettingsTab) => void;
    flagged?: SettingsTab[];
}) {
    const t = useT();
    const can = useCan();

    return (
        <nav aria-label={t('Settings')} className="mb-6 flex gap-1 overflow-x-auto border-b border-slate-200">
            {SETTINGS_TABS.filter((tab) => !ADMINISTRATOR_ONLY.includes(tab.id) || can(['administrator'])).map(
                (tab) => {
                    const selected = tab.id === current;
                    const className = cx(
                        '-mb-px flex shrink-0 items-center gap-1.5 border-b-2 px-4 py-2.5 text-sm font-semibold whitespace-nowrap',
                        selected
                            ? 'border-brand-600 text-brand-700'
                            : 'border-transparent text-ink-500 hover:border-slate-300 hover:text-ink-900',
                    );
                    const label = (
                        <>
                            {t(tab.label)}
                            {flagged.includes(tab.id) && (
                                <span className="size-1.5 rounded-full bg-rose-500" aria-label={t('Has errors')} />
                            )}
                        </>
                    );

                    const page = OWN_PAGES[tab.id];
                    if (onSelect && !page) {
                        return (
                            <button
                                key={tab.id}
                                type="button"
                                aria-current={selected ? 'page' : undefined}
                                onClick={() => onSelect(tab.id)}
                                className={className}
                            >
                                {label}
                            </button>
                        );
                    }

                    const href = page ?? `/admin/settings?tab=${tab.id}`;
                    return (
                        <Link
                            key={tab.id}
                            href={href}
                            aria-current={selected ? 'page' : undefined}
                            className={className}
                        >
                            {label}
                        </Link>
                    );
                },
            )}
        </nav>
    );
}
