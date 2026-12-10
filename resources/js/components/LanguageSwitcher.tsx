import { router, usePage } from '@inertiajs/react';

import { cx } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { Language, SharedProps } from '@/types';

/** The languages this person may switch between: any installed one for staff, the website's for everyone else. */
export function useLanguageChoices(): Language[] {
    const { locale, auth } = usePage<SharedProps>().props;
    if (auth.user?.role === 'admin') return locale.all;

    return locale.switcher ? locale.languages : [];
}

export default function LanguageSwitcher({ dark = false, className }: { dark?: boolean; className?: string }) {
    const { locale } = usePage<SharedProps>().props;
    const choices = useLanguageChoices();
    const t = useT();

    if (choices.length < 2) return null;

    return (
        <label className={cx('relative inline-flex items-center', className)}>
            <span className="sr-only">{t('Language')}</span>
            <svg
                viewBox="0 0 24 24"
                className={cx(
                    'pointer-events-none absolute start-2.5 size-4',
                    dark ? 'text-slate-400' : 'text-ink-500',
                )}
                fill="none"
                stroke="currentColor"
                strokeWidth="1.8"
                aria-hidden
            >
                <circle cx="12" cy="12" r="9" />
                <path d="M3 12h18M12 3c2.5 2.7 3.8 5.7 3.8 9s-1.3 6.3-3.8 9c-2.5-2.7-3.8-5.7-3.8-9S9.5 5.7 12 3Z" />
            </svg>
            <select
                value={locale.current}
                onChange={(event) =>
                    router.put(
                        '/locale',
                        { locale: event.target.value },
                        { preserveScroll: true, preserveState: false },
                    )
                }
                className={cx(
                    'h-9 cursor-pointer appearance-none rounded-lg border pe-3 ps-8 text-sm font-medium focus:outline-none',
                    dark
                        ? 'border-white/15 bg-white/5 text-slate-200 hover:bg-white/10'
                        : 'border-slate-200 bg-white text-ink-700 hover:bg-slate-50',
                )}
            >
                {choices.map((language) => (
                    <option key={language.code} value={language.code} className="text-ink-900">
                        {language.name}
                    </option>
                ))}
            </select>
        </label>
    );
}
