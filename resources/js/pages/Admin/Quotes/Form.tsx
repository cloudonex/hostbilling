import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import ClientSelect from '@/components/ClientSelect';
import LineItemsEditor, { type DraftLine, emptyLine, toLineInput } from '@/components/LineItemsEditor';
import MarkdownEditor from '@/components/MarkdownEditor';
import { Button, ButtonLink, Card, CardHeader, Field, Input, PageHeader, StatusBadge } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { fromCents, toCents, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { ClientOption, Quote, QuoteItem } from '@/types';

export default function Form({
    quote,
    items,
    clients,
}: {
    quote: Quote | null;
    items: QuoteItem[];
    clients: ClientOption[];
}) {
    const t = useT();
    const money = useMoney();
    const validUntil = new Date(Date.now() + 30 * 86_400_000).toISOString().slice(0, 10);
    const locked = Boolean(quote?.invoice_id);
    const form = useForm({
        user_id: quote?.user_id ? String(quote.user_id) : '',
        lead_name: quote?.lead_name ?? '',
        lead_email: quote?.lead_email ?? '',
        subject: quote?.subject ?? '',
        valid_until: quote?.valid_until ?? validUntil,
        discount: fromCents(quote?.discount ?? 0),
        items: (items.length
            ? items.map((item) => ({
                  description: item.description,
                  quantity: String(item.quantity),
                  unit_amount: fromCents(item.unit_amount),
              }))
            : [emptyLine()]) as DraftLine[],
        notes: quote?.notes ?? '',
        terms: quote?.terms ?? '',
    });
    const errors = form.errors as Record<string, string>;

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            user_id: Number(data.user_id) || null,
            lead_name: data.lead_name || null,
            lead_email: data.lead_email || null,
            discount: toCents(data.discount),
            items: toLineInput(data.items),
            notes: data.notes || null,
            terms: data.terms || null,
        }));
        if (quote) form.put(`/admin/quotes/${quote.uuid}`, { preserveScroll: true });
        else form.post('/admin/quotes');
    }

    return (
        <AdminLayout>
            <Head title={quote ? t('Quote :number', { number: quote.number }) : t('New quote')} />
            <Link href="/admin/quotes" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                {t('← Quotes')}
            </Link>
            <PageHeader
                title={
                    quote ? (
                        <span className="flex items-center gap-3">
                            {t('Quote :number', { number: quote.number })} <StatusBadge status={quote.status} />
                        </span>
                    ) : (
                        t('New quote')
                    )
                }
                description={
                    quote
                        ? t('Total :amount', { amount: money(quote.total) })
                        : t('Send a proposal to a client or a lead.')
                }
                actions={
                    quote && (
                        <>
                            {!locked && (
                                <Button
                                    variant="ghost"
                                    onClick={() =>
                                        confirm(t('Delete this quote?')) && router.delete(`/admin/quotes/${quote.uuid}`)
                                    }
                                >
                                    {t('Delete')}
                                </Button>
                            )}
                            <ButtonLink href={`/admin/quotes/${quote.uuid}/pdf`} download variant="secondary">
                                {t('Download PDF')}
                            </ButtonLink>
                            <Button
                                variant="secondary"
                                onClick={() => router.post(`/admin/quotes/${quote.uuid}/delivery`)}
                            >
                                {t('Email quote')}
                            </Button>
                            {locked ? (
                                <ButtonLink href={`/admin/invoices/${quote.invoice_uuid}`}>
                                    {t('View invoice')}
                                </ButtonLink>
                            ) : (
                                <Button onClick={() => router.post(`/admin/quotes/${quote.uuid}/invoice`)}>
                                    {t('Convert to invoice')}
                                </Button>
                            )}
                        </>
                    )
                }
            />
            {errors.user_id && (
                <p className="mb-4 rounded-lg bg-rose-50 px-4 py-3 text-sm font-medium text-rose-700">
                    {t.message(errors.user_id)}
                </p>
            )}
            <form onSubmit={submit} className="space-y-6">
                <Card>
                    <CardHeader
                        title={t('Recipient')}
                        description={t("Choose an existing client, or enter a lead's details.")}
                    />
                    <div className="grid gap-4 p-5 sm:grid-cols-3">
                        <Field label={t('Client')}>
                            <ClientSelect
                                clients={clients}
                                value={form.data.user_id}
                                onChange={(value) => form.setData('user_id', value)}
                                allowEmpty={t('No client (lead)')}
                            />
                        </Field>
                        <Field label={t('Lead name')}>
                            <Input
                                disabled={Boolean(form.data.user_id)}
                                value={form.data.lead_name}
                                onChange={(e) => form.setData('lead_name', e.target.value)}
                            />
                        </Field>
                        <Field label={t('Lead email')} error={errors.lead_email}>
                            <Input
                                type="email"
                                disabled={Boolean(form.data.user_id)}
                                value={form.data.lead_email}
                                onChange={(e) => form.setData('lead_email', e.target.value)}
                            />
                        </Field>
                        <Field label={t('Subject')} error={errors.subject} className="sm:col-span-2">
                            <Input
                                value={form.data.subject}
                                onChange={(e) => form.setData('subject', e.target.value)}
                            />
                        </Field>
                        <Field label={t('Valid until')} error={errors.valid_until}>
                            <Input
                                type="date"
                                value={form.data.valid_until}
                                onChange={(e) => form.setData('valid_until', e.target.value)}
                            />
                        </Field>
                    </div>
                </Card>
                <Card>
                    <CardHeader title={t('Line items')} />
                    <div className="space-y-4 p-5">
                        <LineItemsEditor
                            lines={form.data.items}
                            onChange={(lines) => form.setData('items', lines)}
                            error={
                                errors.items ?? Object.entries(errors).find(([key]) => key.startsWith('items.'))?.[1]
                            }
                        />
                        <div className="ms-auto max-w-48">
                            <Field label={t('Discount')} error={errors.discount}>
                                <Input
                                    inputMode="decimal"
                                    value={form.data.discount}
                                    onChange={(e) => form.setData('discount', e.target.value)}
                                />
                            </Field>
                        </div>
                    </div>
                </Card>
                <Card className="grid gap-4 p-5 sm:grid-cols-2">
                    <Field group label={t('Notes')}>
                        <MarkdownEditor
                            compact
                            value={form.data.notes}
                            onChange={(value) => form.setData('notes', value)}
                        />
                    </Field>
                    <Field group label={t('Terms')}>
                        <MarkdownEditor
                            compact
                            value={form.data.terms}
                            onChange={(value) => form.setData('terms', value)}
                        />
                    </Field>
                </Card>
                {!locked && (
                    <div className="flex justify-end">
                        <Button type="submit" disabled={form.processing}>
                            {quote ? t('Save quote') : t('Create quote')}
                        </Button>
                    </div>
                )}
            </form>
        </AdminLayout>
    );
}
