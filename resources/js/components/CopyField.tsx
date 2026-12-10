import { useState } from 'react';

import { useT } from '@/lib/i18n';

export default function CopyField({
    label,
    value,
    secret = false,
}: {
    label: string;
    value: string | null | undefined;
    secret?: boolean;
}) {
    const t = useT();
    const [revealed, setRevealed] = useState(!secret);
    const [copied, setCopied] = useState(false);
    if (!value) return null;

    return (
        <div>
            <p className="text-xs font-semibold tracking-wide text-ink-500 uppercase">{label}</p>
            <div className="mt-1 flex items-center gap-2 rounded-lg bg-slate-50 px-3 py-2 font-mono text-sm ring-1 ring-slate-200">
                <span className="flex-1 truncate">{revealed ? value : '••••••••••••'}</span>
                {secret && (
                    <button
                        type="button"
                        className="text-xs font-semibold text-brand-600"
                        onClick={() => setRevealed(!revealed)}
                    >
                        {revealed ? t('Hide') : t('Show')}
                    </button>
                )}
                <button
                    type="button"
                    className="text-xs font-semibold text-brand-600"
                    onClick={() => {
                        void navigator.clipboard?.writeText(value);
                        setCopied(true);
                        setTimeout(() => setCopied(false), 1500);
                    }}
                >
                    {copied ? t('Copied') : t('Copy')}
                </button>
            </div>
        </div>
    );
}
