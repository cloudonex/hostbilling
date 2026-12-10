import { Head, Link } from '@inertiajs/react';

import { Card, Empty, PageHeader, StatusBadge, Table, Td, Th } from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { formatDate, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';

type QuoteRow = {
    id: number;
    uuid: string;
    number: string;
    subject: string;
    status: string;
    valid_until: string;
    total: number;
};

export default function Index({ quotes }: { quotes: QuoteRow[] }) {
    const t = useT();
    const money = useMoney();

    return (
        <ClientLayout>
            <Head title={t('Quotes')} />
            <PageHeader title={t('Quotes')} description={t("Proposals we've prepared for you.")} />
            <Card>
                {quotes.length === 0 ? (
                    <Empty
                        title={t('No quotes')}
                        description={t("Contact us for custom requirements and we'll prepare a quote.")}
                    />
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>{t('Quote')}</Th>
                                <Th>{t('Subject')}</Th>
                                <Th>{t('Valid until')}</Th>
                                <Th>{t('Total')}</Th>
                                <Th>{t('Status')}</Th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {quotes.map((quote) => (
                                <tr key={quote.id} className="hover:bg-slate-50">
                                    <Td>
                                        <Link
                                            href={`/client/quotes/${quote.uuid}`}
                                            className="font-semibold hover:text-brand-700"
                                        >
                                            {quote.number}
                                        </Link>
                                    </Td>
                                    <Td>{quote.subject}</Td>
                                    <Td>{formatDate(quote.valid_until)}</Td>
                                    <Td>{money(quote.total)}</Td>
                                    <Td>
                                        <StatusBadge status={quote.status} />
                                    </Td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
            </Card>
        </ClientLayout>
    );
}
