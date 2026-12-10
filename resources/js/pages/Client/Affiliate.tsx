import { Head, router } from '@inertiajs/react';

import CopyField from '@/components/CopyField';
import { Button, Card, CardHeader, Empty, PageHeader, Stat, StatusBadge, Table, Td, Th } from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { bpsToPercent, formatDate, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';

type Affiliate = { id: number; code: string; visits: number; balance: number; withdrawn: number; active: boolean };
type Referral = { id: number; amount: number; commission: number; status: string; created_at: string };
type Program = { enabled: boolean; kind: string; value: number; minimum: number };

export default function Affiliate({
    affiliate,
    referrals,
    link,
    program,
}: {
    affiliate: Affiliate | null;
    referrals: Referral[];
    link: string | null;
    program: Program;
}) {
    const t = useT();
    const money = useMoney();
    const commission =
        program.kind === 'percent'
            ? t(':percent of every first payment', { percent: bpsToPercent(program.value) })
            : t(':amount per referred order', { amount: money(program.value) });

    return (
        <ClientLayout>
            <Head title={t('Affiliate program')} />
            <PageHeader
                title={t('Affiliate program')}
                description={t('Earn :commission when people you refer become customers.', { commission })}
            />

            {!affiliate ? (
                <Card className="p-10 text-center">
                    <p className="text-lg font-bold">{t('Start earning with your referral link')}</p>
                    <p className="mx-auto mt-2 max-w-md text-sm text-ink-500">
                        {t(
                            'Share your link. When someone orders, you earn a commission once their invoice is paid. Withdraw as account credit once you reach :minimum.',
                            { minimum: money(program.minimum) },
                        )}
                    </p>
                    <Button
                        className="mt-6"
                        disabled={!program.enabled}
                        onClick={() => router.post('/client/affiliate')}
                    >
                        {t('Activate my affiliate account')}
                    </Button>
                </Card>
            ) : (
                <div className="space-y-6">
                    <Card className="p-5">
                        <CopyField label={t('Your referral link')} value={link} />
                    </Card>
                    <div className="grid gap-4 sm:grid-cols-4">
                        <Stat label={t('Clicks')} value={affiliate.visits} />
                        <Stat label={t('Referrals')} value={referrals.length} />
                        <Stat label={t('Available balance')} value={money(affiliate.balance)} tone="good" />
                        <Stat label={t('Withdrawn')} value={money(affiliate.withdrawn)} />
                    </div>
                    <Card>
                        <CardHeader
                            title={t('Referrals')}
                            actions={
                                <Button
                                    size="sm"
                                    disabled={affiliate.balance < program.minimum}
                                    onClick={() => router.post('/client/affiliate/withdrawal')}
                                >
                                    {t('Withdraw to credit')}
                                </Button>
                            }
                        />
                        {referrals.length === 0 ? (
                            <Empty title={t('No referrals yet')} description={t('Share your link to start earning.')} />
                        ) : (
                            <Table>
                                <thead>
                                    <tr>
                                        <Th>{t('Date')}</Th>
                                        <Th>{t('Order amount')}</Th>
                                        <Th>{t('Commission')}</Th>
                                        <Th>{t('Status')}</Th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-slate-100">
                                    {referrals.map((referral) => (
                                        <tr key={referral.id}>
                                            <Td>{formatDate(referral.created_at)}</Td>
                                            <Td>{money(referral.amount)}</Td>
                                            <Td className="font-semibold">{money(referral.commission)}</Td>
                                            <Td>
                                                <StatusBadge status={referral.status} />
                                            </Td>
                                        </tr>
                                    ))}
                                </tbody>
                            </Table>
                        )}
                    </Card>
                </div>
            )}
        </ClientLayout>
    );
}
