import { usePage } from '@inertiajs/react';
import { useState } from 'react';

import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

const DISMISSED = 'demo-notice-dismissed';

/** A small corner note on the shared demo, which can be closed for screenshots. */
export default function DemoNotice() {
    const { demo } = usePage<SharedProps>().props;
    const t = useT();
    const [hidden, setHidden] = useState(
        () => typeof window !== 'undefined' && sessionStorage.getItem(DISMISSED) === '1',
    );

    if (!demo || hidden) return null;

    return (
        <div className="fixed bottom-4 start-4 z-50 flex max-w-xs items-start gap-3 rounded-xl bg-slate-900/95 px-4 py-3 text-xs text-white shadow-lg ring-1 ring-white/10">
            <div>
                <p className="font-semibold">{t('Live demo')}</p>
                <p className="mt-0.5 text-slate-300">
                    {t('Everything resets every hour. Uploads, emails and a few settings are turned off.')}
                </p>
            </div>
            <button
                type="button"
                onClick={() => {
                    sessionStorage.setItem(DISMISSED, '1');
                    setHidden(true);
                }}
                className="-me-1 rounded p-0.5 text-slate-400 hover:text-white"
                aria-label={t('Close')}
            >
                <svg viewBox="0 0 20 20" className="size-4" fill="currentColor" aria-hidden="true">
                    <path d="M6.28 5.22a.75.75 0 0 0-1.06 1.06L8.94 10l-3.72 3.72a.75.75 0 1 0 1.06 1.06L10 11.06l3.72 3.72a.75.75 0 1 0 1.06-1.06L11.06 10l3.72-3.72a.75.75 0 0 0-1.06-1.06L10 8.94 6.28 5.22Z" />
                </svg>
            </button>
        </div>
    );
}
