import { Head, router } from '@inertiajs/react';

import DomainSearchBox from '@/components/DomainSearchBox';
import { Button, StatusBadge } from '@/components/ui';
import SiteLayout from '@/layouts/SiteLayout';
import { useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Tld } from '@/types';

type Result = {
    domain: string;
    tld: string;
    status: 'available' | 'taken' | 'unknown';
    register_price: number;
    transfer_price: number;
    renew_price: number;
    exact: boolean;
};

export default function Search({
    query,
    results,
    error,
    tlds,
}: {
    query: string;
    results: Result[];
    error: string | null;
    tlds: Tld[];
}) {
    const t = useT();
    const money = useMoney();
    const add = (domain: string, mode: 'register' | 'transfer') => router.post('/cart/domains', { domain, mode });

    return (
        <SiteLayout>
            <Head title={t('Domain names')} />
            <section className="bg-linear-to-b from-brand-50 to-white">
                <div className="mx-auto max-w-3xl px-4 pt-16 pb-12 text-center sm:px-6">
                    <h1 className="text-4xl font-extrabold tracking-tight sm:text-5xl">{t('Find your domain')}</h1>
                    <p className="mt-3 text-ink-500">
                        {t('Search, register or transfer a domain. Free WHOIS privacy where supported.')}
                    </p>
                    <div className="mt-8">
                        <DomainSearchBox initial={query} large />
                    </div>
                    {error && <p className="mt-3 text-sm font-medium text-rose-600">{t.message(error)}</p>}
                </div>
            </section>

            <section className="mx-auto max-w-3xl px-4 pb-20 sm:px-6">
                {results.length > 0 && (
                    <div className="space-y-3">
                        {results.map((result) => (
                            <div
                                key={result.domain}
                                className={`flex flex-wrap items-center justify-between gap-4 rounded-2xl border bg-white p-5 ${result.exact ? 'border-brand-300 shadow-md' : 'border-slate-200'}`}
                            >
                                <div>
                                    <p className="text-lg font-bold">{result.domain}</p>
                                    <div className="mt-1 flex items-center gap-2 text-xs text-ink-500">
                                        <StatusBadge status={result.status === 'unknown' ? 'pending' : result.status} />
                                        {result.status === 'unknown' && (
                                            <span>{t("Couldn't confirm availability")}</span>
                                        )}
                                        <span>{t('Renews at :price/yr', { price: money(result.renew_price) })}</span>
                                    </div>
                                </div>
                                <div className="flex items-center gap-4">
                                    {result.status === 'taken' ? (
                                        <>
                                            <span className="text-sm text-ink-500">
                                                {t('Transfer :price', { price: money(result.transfer_price) })}
                                            </span>
                                            <Button variant="secondary" onClick={() => add(result.domain, 'transfer')}>
                                                {t('Transfer')}
                                            </Button>
                                        </>
                                    ) : (
                                        <>
                                            <span className="text-lg font-bold">
                                                {money(result.register_price)}
                                                <span className="text-xs font-medium text-ink-500">{t('/yr')}</span>
                                            </span>
                                            <Button onClick={() => add(result.domain, 'register')}>
                                                {t('Add to cart')}
                                            </Button>
                                        </>
                                    )}
                                </div>
                            </div>
                        ))}
                    </div>
                )}

                <h2 className="mt-14 text-xl font-bold">{t('Domain pricing')}</h2>
                <div className="mt-4 overflow-hidden rounded-2xl border border-slate-200">
                    <table className="min-w-full divide-y divide-slate-100 text-sm">
                        <thead className="bg-slate-50 text-start text-xs font-semibold tracking-wide text-ink-500 uppercase">
                            <tr>
                                <th className="px-5 py-3">{t('Extension')}</th>
                                <th className="px-5 py-3">{t('Register')}</th>
                                <th className="px-5 py-3">{t('Transfer')}</th>
                                <th className="px-5 py-3">{t('Renew')}</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {tlds.map((tld) => (
                                <tr key={tld.id}>
                                    <td className="px-5 py-3 font-semibold">{tld.tld}</td>
                                    <td className="px-5 py-3">{money(tld.register_price)}</td>
                                    <td className="px-5 py-3">{money(tld.transfer_price)}</td>
                                    <td className="px-5 py-3">{money(tld.renew_price)}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            </section>
        </SiteLayout>
    );
}
