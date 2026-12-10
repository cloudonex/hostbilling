import RichText from '@/components/RichText';
import { StatusBadge } from '@/components/ui';
import TaxRows from '@/components/TaxRows';
import { formatDate, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Quote, QuoteItem } from '@/types';

export default function QuoteDocument({
    quote,
    items,
    notes,
    terms,
}: {
    quote: Quote;
    items: QuoteItem[];
    /** Safe HTML from the quote's markdown notes and terms. */
    notes: string | null;
    terms: string | null;
}) {
    const t = useT();
    const money = useMoney();

    return (
        <div className="rounded-2xl border border-slate-200 bg-white p-8 shadow-sm">
            <div className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <p className="text-sm font-semibold tracking-wide text-ink-500 uppercase">
                        {t('Quote :number', { number: quote.number })}
                    </p>
                    <p className="mt-1 text-2xl font-extrabold">{quote.subject}</p>
                </div>
                <div className="text-end text-sm">
                    <StatusBadge status={quote.status} />
                    <p className="mt-2 text-ink-500">
                        {t('Valid until :date', { date: formatDate(quote.valid_until) })}
                    </p>
                </div>
            </div>
            <table className="mt-8 w-full text-sm">
                <thead>
                    <tr className="border-b border-slate-200 text-start text-xs font-semibold tracking-wide text-ink-500 uppercase">
                        <th className="py-2">{t('Description')}</th>
                        <th className="w-16 py-2 text-end">{t('Qty')}</th>
                        <th className="w-28 py-2 text-end">{t('Unit')}</th>
                        <th className="w-28 py-2 text-end">{t('Amount')}</th>
                    </tr>
                </thead>
                <tbody className="divide-y divide-slate-100">
                    {items.map((item, index) => (
                        <tr key={index}>
                            <td className="py-3 pe-4 whitespace-pre-line">{item.description}</td>
                            <td className="py-3 text-end">{item.quantity}</td>
                            <td className="py-3 text-end">{money(item.unit_amount)}</td>
                            <td className="py-3 text-end font-medium">{money(item.amount)}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
            <div className="mt-6 ms-auto max-w-xs space-y-1.5 text-sm">
                <div className="flex justify-between">
                    <span className="text-ink-500">{t('Subtotal')}</span>
                    <span>{money(quote.subtotal)}</span>
                </div>
                {quote.discount > 0 && (
                    <div className="flex justify-between">
                        <span className="text-ink-500">{t('Discount')}</span>
                        <span>-{money(quote.discount)}</span>
                    </div>
                )}
                {!quote.tax_inclusive && <TaxRows taxes={quote.taxes} inclusive={false} money={money} />}
                <div className="flex justify-between border-t border-slate-200 pt-2 text-base font-bold">
                    <span>{t('Total')}</span>
                    <span>{money(quote.total)}</span>
                </div>
                {quote.tax_inclusive && <TaxRows taxes={quote.taxes} inclusive money={money} className="text-xs" />}
            </div>
            {quote.tax_note && <p className="mt-6 text-sm text-ink-500">{t(quote.tax_note)}</p>}
            {(quote.seller_tax_id || quote.customer_tax_id) && (
                <div className="mt-4 space-y-0.5 text-xs text-ink-500">
                    {quote.seller_tax_id && <p>{t('Our tax number: :id', { id: quote.seller_tax_id })}</p>}
                    {quote.customer_tax_id && <p>{t('Your tax number: :id', { id: quote.customer_tax_id })}</p>}
                </div>
            )}
            {notes && <RichText compact html={notes} className="mt-8" />}
            {terms && (
                <div className="mt-6 border-t border-slate-100 pt-4">
                    <p className="text-xs font-semibold tracking-wide text-ink-500 uppercase">{t('Terms')}</p>
                    <RichText compact html={terms} className="mt-1 text-ink-500" />
                </div>
            )}
        </div>
    );
}
