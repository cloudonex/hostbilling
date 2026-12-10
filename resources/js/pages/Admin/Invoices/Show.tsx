import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import InvoiceDocument, { type Party } from '@/components/InvoiceDocument';
import MarkdownEditor from '@/components/MarkdownEditor';
import { Button, ButtonLink, Card, CardHeader, Field, Input, Select } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useCan } from '@/lib/access';
import { fromCents, toCents, useMoney } from '@/lib/format';
import { tk, useT } from '@/lib/i18n';
import type { Invoice, InvoiceItem, PaymentRow } from '@/types';

type Props = {
    invoice: Invoice;
    items: InvoiceItem[];
    payments: PaymentRow[];
    balance: number;
    company: Party;
    client: Party & { credit: number; uuid: string };
    notes: string | null;
};

function ShowPage({ invoice, items, payments, balance, company, client, notes }: Props) {
    const t = useT();
    const can = useCan();
    const money = useMoney();
    const details = useForm({ status: invoice.status, due_date: invoice.due_date, notes: invoice.notes ?? '' });
    const payment = useForm({ amount: fromCents(balance), gateway: 'bank', reference: '', fee: '', notes: '' });

    function saveDetails(event: FormEvent) {
        event.preventDefault();
        details.transform((data) => ({ ...data, notes: data.notes || null }));
        details.put(`/admin/invoices/${invoice.uuid}`, { preserveScroll: true });
    }

    function addPayment(event: FormEvent) {
        event.preventDefault();
        payment.transform((data) => ({
            ...data,
            amount: toCents(data.amount),
            fee: toCents(data.fee),
            reference: data.reference || null,
            notes: data.notes || null,
        }));
        payment.post(`/admin/invoices/${invoice.uuid}/payments`, { preserveScroll: true });
    }

    return (
        <AdminLayout>
            <Head title={t('Invoice :number', { number: invoice.number })} />
            <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                <Link href="/admin/invoices" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                    {t('← Invoices')}
                </Link>
                <div className="flex gap-2">
                    <Link
                        href={`/admin/clients/${client.uuid}`}
                        className="inline-flex h-8 items-center rounded-lg px-3 text-xs font-semibold ring-1 ring-slate-200 hover:bg-slate-50"
                    >
                        {t('View client')}
                    </Link>
                    {can('invoices.manage') && invoice.status === 'unpaid' && (
                        <Button
                            variant="secondary"
                            size="sm"
                            onClick={() =>
                                router.post(`/admin/invoices/${invoice.uuid}/reminder`, {}, { preserveScroll: true })
                            }
                        >
                            {t('Email to client')}
                        </Button>
                    )}
                    <ButtonLink href={`/admin/invoices/${invoice.uuid}/pdf`} download variant="secondary" size="sm">
                        {t('Download PDF')}
                    </ButtonLink>
                    <Button variant="secondary" size="sm" onClick={() => window.print()}>
                        {t('Print')}
                    </Button>
                </div>
            </div>
            <div className="grid gap-6 xl:grid-cols-[1fr_340px]">
                <InvoiceDocument
                    invoice={invoice}
                    items={items}
                    payments={payments}
                    company={company}
                    client={client}
                    notes={notes}
                />
                <div className="space-y-6 print:hidden">
                    {can('invoices.manage') && invoice.status !== 'cancelled' && balance > 0 && (
                        <Card>
                            <CardHeader
                                title={t('Record payment')}
                                description={t('Balance :amount', { amount: money(balance) })}
                            />
                            <form onSubmit={addPayment} className="space-y-3 p-5">
                                <div className="grid grid-cols-2 gap-3">
                                    <Field label={t('Amount')} error={payment.errors.amount}>
                                        <Input
                                            inputMode="decimal"
                                            value={payment.data.amount}
                                            onChange={(e) => payment.setData('amount', e.target.value)}
                                        />
                                    </Field>
                                    <Field label={t('Method')}>
                                        <Select
                                            value={payment.data.gateway}
                                            onChange={(e) => payment.setData('gateway', e.target.value)}
                                        >
                                            <option value="bank">{t('Bank transfer')}</option>
                                            <option value="cash">{t('Cash')}</option>
                                            <option value="cheque">{t('Cheque')}</option>
                                            <option value="stripe">Stripe</option>
                                            <option value="paypal">PayPal</option>
                                            <option value="other">{t('Other')}</option>
                                        </Select>
                                    </Field>
                                    <Field label={t('Reference')}>
                                        <Input
                                            value={payment.data.reference}
                                            onChange={(e) => payment.setData('reference', e.target.value)}
                                        />
                                    </Field>
                                    <Field label={t('Fee')}>
                                        <Input
                                            inputMode="decimal"
                                            placeholder="0.00"
                                            value={payment.data.fee}
                                            onChange={(e) => payment.setData('fee', e.target.value)}
                                        />
                                    </Field>
                                </div>
                                <Button type="submit" className="w-full" disabled={payment.processing}>
                                    {t('Add payment')}
                                </Button>
                            </form>
                        </Card>
                    )}
                    {can('invoices.manage') && (
                        <Card>
                            <CardHeader title={t('Invoice settings')} />
                            <form onSubmit={saveDetails} className="space-y-3 p-5">
                                <Field label={t('Status')} error={details.errors.status}>
                                    <Select
                                        value={details.data.status}
                                        onChange={(e) => details.setData('status', e.target.value)}
                                    >
                                        {[tk('unpaid'), tk('paid'), tk('cancelled'), tk('refunded')].map((status) => (
                                            <option key={status} value={status}>
                                                {t(status)}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field label={t('Due date')} error={details.errors.due_date}>
                                    <Input
                                        type="date"
                                        value={details.data.due_date}
                                        onChange={(e) => details.setData('due_date', e.target.value)}
                                    />
                                </Field>
                                <Field group label={t('Notes')}>
                                    <MarkdownEditor
                                        compact
                                        value={details.data.notes}
                                        onChange={(value) => details.setData('notes', value)}
                                    />
                                </Field>
                                <Button
                                    type="submit"
                                    variant="secondary"
                                    className="w-full"
                                    disabled={details.processing}
                                >
                                    {t('Save')}
                                </Button>
                            </form>
                        </Card>
                    )}
                </div>
            </div>
        </AdminLayout>
    );
}

/** Re-mounts the page's forms when the record changes so they never resubmit stale values. */
export default function Show(props: Props) {
    return (
        <ShowPage key={`${props.invoice.status}-${props.invoice.amount_paid}-${props.invoice.due_date}`} {...props} />
    );
}
