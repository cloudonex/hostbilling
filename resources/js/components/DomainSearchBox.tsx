import { router } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import { useT } from '@/lib/i18n';

export default function DomainSearchBox({ initial = '', large = false }: { initial?: string; large?: boolean }) {
    const t = useT();
    const [query, setQuery] = useState(initial);

    function submit(event: FormEvent) {
        event.preventDefault();
        if (query.trim()) {
            router.get('/domains', { q: query.trim() });
        }
    }

    return (
        <form onSubmit={submit} className="flex w-full gap-2 rounded-2xl bg-white p-2 shadow-lg ring-1 ring-slate-200">
            <input
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                placeholder={t('Find your perfect domain name')}
                className={
                    large
                        ? 'h-14 flex-1 rounded-xl px-4 text-lg outline-none'
                        : 'h-11 flex-1 rounded-xl px-3 outline-none'
                }
            />
            <button
                type="submit"
                className={
                    large
                        ? 'rounded-xl bg-brand-600 px-8 font-bold text-white hover:bg-brand-700'
                        : 'rounded-xl bg-brand-600 px-5 text-sm font-bold text-white hover:bg-brand-700'
                }
            >
                {t('Search')}
            </button>
        </form>
    );
}
