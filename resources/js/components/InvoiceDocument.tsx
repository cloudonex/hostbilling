import RichText from '@/components/RichText';
import { StatusBadge } from '@/components/ui';
import { usePage } from '@inertiajs/react';

import TaxRows from '@/components/TaxRows';
import { formatDate, formatDateTime, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import { countryName } from '@/lib/regions';
import type { Invoice, InvoiceItem, PaymentRow, SharedProps } from '@/types';

export type Party = {
    name: string;
    email: string;
    company?: string | null;
    address?: string;
    address1?: string | null;
    address2?: string | null;
    city?: string | null;
    state?: string | null;
    postcode?: string | null;
    country?: string | null;
};

export default function InvoiceDocument({
    invoice,
    items,
    payments,
    company,
    client,
    notes,
}: {
    /** Safe HTML from the invoice's markdown notes. */
    notes?: string | null;
    invoice: Invoice;
    items: InvoiceItem[];
    payments: PaymentRow[];
    company: Party;
    client: Party;
}) {
    const t = useT();
    const money = useMoney();
    const { locale } = usePage<SharedProps>().props;
    const clientAddress = [
        client.company,
        client.address1,
        client.address2,
        [client.city, client.state, client.postcode].filter(Boolean).join(', '),
        client.country && countryName(client.country, locale.current),
    ].filter(Boolean);

    return (
        <div className="rounded-2xl border border-slate-200 bg-white p-8 shadow-sm print:border-0 print:shadow-none">
            <div className="flex flex-wrap items-start justify-between gap-6">
                <div>
                    <p className="text-sm font-semibold tracking-wide text-ink-500 uppercase">{t('Invoice')}</p>
                    <p className="mt-1 text-3xl font-extrabold">{invoice.number}</p>
                    <StatusBadge status={invoice.status} className="mt-2" />
                </div>
                <div className="text-end text-sm">
                    <p className="font-bold">{company.name}</p>
                    <p className="whitespace-pre-line text-ink-500">{company.address}</p>
                    <p className="text-ink-500">{company.email}</p>
                    {invoice.seller_tax_id && (
                        <p className="text-ink-500">{t('Tax number: :id', { id: invoice.seller_tax_id })}</p>
                    )}
                </div>
            </div>

            <div className="mt-8 grid gap-6 text-sm sm:grid-cols-3">
                <div>
                    <p className="text-xs font-semibold tracking-wide text-ink-500 uppercase">{t('Billed to')}</p>
                    <p className="mt-1 font-semibold">{client.name}</p>
                    {clientAddress.map((line, index) => (
                        <p key={index} className="text-ink-500">
                            {line}
                        </p>
                    ))}
                    <p className="text-ink-500">{client.email}</p>
                    {invoice.customer_tax_id && (
                        <p className="text-ink-500">{t('Tax number: :id', { id: invoice.customer_tax_id })}</p>
                    )}
                </div>
                <div>
                    <p className="text-xs font-semibold tracking-wide text-ink-500 uppercase">{t('Issued')}</p>
                    <p className="mt-1">{formatDate(invoice.issue_date)}</p>
                    <p className="mt-3 text-xs font-semibold tracking-wide text-ink-500 uppercase">{t('Due')}</p>
                    <p className="mt-1">{formatDate(invoice.due_date)}</p>
                </div>
                <div className="sm:text-end">
                    <p className="text-xs font-semibold tracking-wide text-ink-500 uppercase">{t('Balance due')}</p>
                    <p className="mt-1 text-2xl font-extrabold">
                        {money(Math.max(invoice.total - invoice.amount_paid, 0))}
                    </p>
                    {invoice.paid_at && (
                        <p className="text-xs text-emerald-700">
                            {t('Paid :date', { date: formatDateTime(invoice.paid_at) })}
                        </p>
                    )}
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
                    {items.map((item) => (
                        <tr key={item.id}>
                            <td className="py-3 pe-4">
                                <p className="whitespace-pre-line">{item.description}</p>
                                {item.period_start && item.period_end && (
                                    <p className="text-xs text-ink-500">
                                        {formatDate(item.period_start)} – {formatDate(item.period_end)}
                                    </p>
                                )}
                            </td>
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
                    <span>{money(invoice.subtotal)}</span>
                </div>
                {invoice.discount > 0 && (
                    <div className="flex justify-between">
                        <span className="text-ink-500">{t('Discount')}</span>
                        <span>-{money(invoice.discount)}</span>
                    </div>
                )}
                {!invoice.tax_inclusive && <TaxRows taxes={invoice.taxes} inclusive={false} money={money} />}
                <div className="flex justify-between border-t border-slate-200 pt-2 text-base font-bold">
                    <span>{t('Total')}</span>
                    <span>{money(invoice.total)}</span>
                </div>
                {invoice.tax_inclusive && <TaxRows taxes={invoice.taxes} inclusive money={money} className="text-xs" />}
                {invoice.amount_paid > 0 && (
                    <div className="flex justify-between text-emerald-700">
                        <span>{t('Paid')}</span>
                        <span>-{money(invoice.amount_paid)}</span>
                    </div>
                )}
            </div>

            {payments.length > 0 && (
                <div className="mt-8">
                    <p className="text-xs font-semibold tracking-wide text-ink-500 uppercase">{t('Transactions')}</p>
                    <div className="mt-2 divide-y divide-slate-100 text-sm">
                        {payments.map((payment) => (
                            <div key={payment.id} className="flex justify-between py-2">
                                <span>
                                    <span className="capitalize">{payment.gateway}</span>
                                    <span className="ms-2 text-ink-500">{payment.reference}</span>
                                </span>
                                <span>
                                    <span className="me-4 text-ink-500">{formatDateTime(payment.created_at)}</span>
                                    {money(payment.amount)}
                                </span>
                            </div>
                        ))}
                    </div>
                </div>
            )}

            {invoice.tax_note && <p className="mt-6 text-sm text-ink-500">{t(invoice.tax_note)}</p>}

            {notes && <RichText compact html={notes} className="mt-8 border-t border-slate-100 pt-4 text-ink-500" />}
        </div>
    );
}
