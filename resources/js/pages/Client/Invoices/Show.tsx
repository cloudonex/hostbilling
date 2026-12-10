import { Head, Link, router } from '@inertiajs/react';

import InvoiceDocument, { type Party } from '@/components/InvoiceDocument';
import RichText from '@/components/RichText';
import { Button, ButtonLink, Card, CardHeader } from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Invoice, InvoiceItem, PaymentRow } from '@/types';

type Props = {
    invoice: Invoice;
    items: InvoiceItem[];
    payments: PaymentRow[];
    balance: number;
    company: Party;
    client: Party & { credit: number };
    notes: string | null;
    gateways: { stripe: boolean; paypal: boolean; manual: { title: string; instructions: string } | null };
};

export default function Show({ invoice, items, payments, balance, company, client, notes, gateways }: Props) {
    const t = useT();
    const money = useMoney();
    const placed = typeof window !== 'undefined' && new URLSearchParams(window.location.search).has('placed');
    const payable = invoice.status === 'unpaid' && balance > 0;

    return (
        <ClientLayout>
            <Head title={t('Invoice :number', { number: invoice.number })} />
            <div className="mb-4 flex items-center justify-between print:hidden">
                <Link href="/client/invoices" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                    <span className="inline-block rtl:-scale-x-100">←</span> {t('Invoices')}
                </Link>
                <div className="flex gap-2">
                    <ButtonLink href={`/client/invoices/${invoice.uuid}/pdf`} download variant="secondary" size="sm">
                        {t('Download PDF')}
                    </ButtonLink>
                    <Button variant="secondary" size="sm" onClick={() => window.print()}>
                        {t('Print')}
                    </Button>
                </div>
            </div>

            {placed && (
                <div className="mb-6 rounded-2xl border border-emerald-200 bg-emerald-50 px-5 py-4 text-sm text-emerald-900 print:hidden">
                    <p className="font-semibold">{t('Thank you — your order has been placed!')}</p>
                    <p className="mt-1">
                        {payable
                            ? t('Complete the payment below and we will start setting things up.')
                            : t('We are setting up your services now. You will get an email when they are ready.')}
                    </p>
                </div>
            )}

            <div className="grid gap-6 lg:grid-cols-[1fr_320px]">
                <InvoiceDocument
                    invoice={invoice}
                    items={items}
                    payments={payments}
                    company={company}
                    client={client}
                    notes={notes}
                />

                {payable && (
                    <div className="space-y-4 print:hidden">
                        {(gateways.stripe || gateways.paypal || client.credit > 0) && (
                            <Card>
                                <CardHeader
                                    title={t('Pay this invoice')}
                                    description={t('Balance due :amount', { amount: money(balance) })}
                                />
                                <div className="space-y-2 p-5">
                                    {gateways.stripe && (
                                        <a
                                            href={`/client/invoices/${invoice.uuid}/pay/stripe`}
                                            className="flex h-11 items-center justify-center rounded-lg bg-brand-600 text-sm font-semibold text-white hover:bg-brand-700"
                                        >
                                            {t('Pay with card')}
                                        </a>
                                    )}
                                    {gateways.paypal && (
                                        <a
                                            href={`/client/invoices/${invoice.uuid}/pay/paypal`}
                                            className="flex h-11 items-center justify-center rounded-lg bg-[#ffc439] text-sm font-bold text-[#003087] hover:brightness-95"
                                        >
                                            {t('Pay with PayPal')}
                                        </a>
                                    )}
                                    {client.credit > 0 && (
                                        <Button
                                            variant="secondary"
                                            className="w-full"
                                            onClick={() => router.post(`/client/invoices/${invoice.uuid}/credit`)}
                                        >
                                            {t('Apply :amount credit', {
                                                amount: money(Math.min(client.credit, balance)),
                                            })}
                                        </Button>
                                    )}
                                </div>
                            </Card>
                        )}
                        {gateways.manual && (
                            <Card className="p-5">
                                <p className="text-sm font-semibold">{gateways.manual.title}</p>
                                <RichText compact html={gateways.manual.instructions} className="mt-2 text-ink-500" />
                                <p className="mt-3 text-xs text-ink-500">
                                    {t('Use invoice number :number as your payment reference.', {
                                        number: invoice.number,
                                    })}
                                </p>
                            </Card>
                        )}
                    </div>
                )}
            </div>
        </ClientLayout>
    );
}
