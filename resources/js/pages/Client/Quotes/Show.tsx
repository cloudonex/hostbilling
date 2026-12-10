import { Head, Link, router } from '@inertiajs/react';

import QuoteDocument from '@/components/QuoteDocument';
import { Button, ButtonLink } from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { useT } from '@/lib/i18n';
import type { Quote, QuoteItem } from '@/types';

export default function Show({
    quote,
    items,
    notes,
    terms,
}: {
    quote: Quote;
    items: QuoteItem[];
    notes: string | null;
    terms: string | null;
}) {
    const t = useT();
    const respond = (decision: 'accept' | 'decline') =>
        router.post(`/client/quotes/${quote.uuid}/response`, { decision });

    return (
        <ClientLayout>
            <Head title={t('Quote :number', { number: quote.number })} />
            <div className="flex items-center justify-between">
                <Link href="/client/quotes" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                    <span className="inline-block rtl:-scale-x-100">←</span> {t('Quotes')}
                </Link>
                <ButtonLink href={`/client/quotes/${quote.uuid}/pdf`} download variant="secondary" size="sm">
                    {t('Download PDF')}
                </ButtonLink>
            </div>
            <div className="mt-4 space-y-6">
                <QuoteDocument quote={quote} items={items} notes={notes} terms={terms} />
                {quote.status === 'sent' && (
                    <div className="flex justify-end gap-3">
                        <Button variant="secondary" onClick={() => respond('decline')}>
                            {t('Decline')}
                        </Button>
                        <Button onClick={() => respond('accept')}>{t('Accept quote')}</Button>
                    </div>
                )}
                {quote.invoice_id && (
                    <div className="flex justify-end">
                        <ButtonLink href={`/client/invoices/${quote.invoice_uuid}`}>{t('View invoice')}</ButtonLink>
                    </div>
                )}
            </div>
        </ClientLayout>
    );
}
