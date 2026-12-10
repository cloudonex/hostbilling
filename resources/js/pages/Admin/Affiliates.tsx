import { Head, Link, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import {
    Button,
    Card,
    CardHeader,
    Checkbox,
    Empty,
    Field,
    Input,
    Modal,
    PageHeader,
    Select,
    StatusBadge,
    Table,
    Td,
    Th,
} from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { bpsToPercent, formatDate, toCents, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';

type Affiliate = {
    id: number;
    uuid: string;
    user_id: number;
    user_uuid: string;
    client: string;
    email: string;
    code: string;
    commission_kind: string | null;
    commission_value: number | null;
    visits: number;
    balance: number;
    withdrawn: number;
    active: boolean;
    referrals: number;
    pending: number;
};
type Referral = {
    id: number;
    affiliate: string;
    order_id: number | null;
    order_uuid: string | null;
    order_number: string | null;
    referred: string | null;
    amount: number;
    commission: number;
    status: string;
    created_at: string;
};

export default function Affiliates({ affiliates, referrals }: { affiliates: Affiliate[]; referrals: Referral[] }) {
    const t = useT();
    const money = useMoney();
    const [editing, setEditing] = useState<Affiliate | null>(null);
    const [paying, setPaying] = useState<Affiliate | null>(null);

    return (
        <AdminLayout>
            <Head title={t('Affiliates')} />
            <PageHeader
                title={t('Affiliates')}
                description={t('Program defaults live in Settings. Override commission per affiliate here.')}
            />
            <div className="space-y-6">
                <Card>
                    {affiliates.length === 0 ? (
                        <Empty title={t('No affiliates yet')} description={t('Clients can join from their portal.')} />
                    ) : (
                        <Table>
                            <thead>
                                <tr>
                                    <Th>{t('Affiliate')}</Th>
                                    <Th>{t('Commission')}</Th>
                                    <Th>{t('Clicks')}</Th>
                                    <Th>{t('Referrals')}</Th>
                                    <Th>{t('Pending')}</Th>
                                    <Th>{t('Balance')}</Th>
                                    <Th />
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100">
                                {affiliates.map((affiliate) => (
                                    <tr key={affiliate.id}>
                                        <Td>
                                            <Link
                                                href={`/admin/clients/${affiliate.user_uuid}`}
                                                className="font-semibold hover:text-brand-700"
                                            >
                                                {affiliate.client}
                                            </Link>
                                            <p className="text-xs text-ink-500">
                                                ?ref={affiliate.code} {!affiliate.active && t('· disabled')}
                                            </p>
                                        </Td>
                                        <Td>
                                            {affiliate.commission_kind
                                                ? affiliate.commission_kind === 'percent'
                                                    ? bpsToPercent(affiliate.commission_value ?? 0)
                                                    : money(affiliate.commission_value ?? 0)
                                                : t('Default')}
                                        </Td>
                                        <Td>{affiliate.visits}</Td>
                                        <Td>{affiliate.referrals}</Td>
                                        <Td>{money(affiliate.pending)}</Td>
                                        <Td className="font-semibold">{money(affiliate.balance)}</Td>
                                        <Td className="text-end whitespace-nowrap">
                                            <Button variant="ghost" size="sm" onClick={() => setEditing(affiliate)}>
                                                {t('Edit')}
                                            </Button>
                                            <Button
                                                variant="secondary"
                                                size="sm"
                                                disabled={affiliate.balance <= 0}
                                                onClick={() => setPaying(affiliate)}
                                            >
                                                {t('Record payout')}
                                            </Button>
                                        </Td>
                                    </tr>
                                ))}
                            </tbody>
                        </Table>
                    )}
                </Card>
                <Card>
                    <CardHeader
                        title={t('Recent referrals')}
                        description={t('Commissions become available once the referred invoice is paid.')}
                    />
                    {referrals.length === 0 ? (
                        <Empty title={t('No referrals yet')} />
                    ) : (
                        <Table>
                            <thead>
                                <tr>
                                    <Th>{t('Date')}</Th>
                                    <Th>{t('Affiliate')}</Th>
                                    <Th>{t('Referred')}</Th>
                                    <Th>{t('Order')}</Th>
                                    <Th>{t('Commission')}</Th>
                                    <Th>{t('Status')}</Th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100">
                                {referrals.map((referral) => (
                                    <tr key={referral.id}>
                                        <Td>{formatDate(referral.created_at)}</Td>
                                        <Td>{referral.affiliate}</Td>
                                        <Td>{referral.referred ?? '—'}</Td>
                                        <Td>
                                            {referral.order_id ? (
                                                <Link
                                                    href={`/admin/orders/${referral.order_uuid}`}
                                                    className="hover:text-brand-700"
                                                >
                                                    {referral.order_number}
                                                </Link>
                                            ) : (
                                                '—'
                                            )}
                                            <p className="text-xs text-ink-500">{money(referral.amount)}</p>
                                        </Td>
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
            <Modal
                open={editing !== null}
                onClose={() => setEditing(null)}
                title={t('Edit :name', { name: editing?.client ?? '' })}
            >
                {editing && <AffiliateForm affiliate={editing} onDone={() => setEditing(null)} />}
            </Modal>
            <Modal
                open={paying !== null}
                onClose={() => setPaying(null)}
                title={t('Payout to :name', { name: paying?.client ?? '' })}
            >
                {paying && <PayoutForm affiliate={paying} onDone={() => setPaying(null)} />}
            </Modal>
        </AdminLayout>
    );
}

function AffiliateForm({ affiliate, onDone }: { affiliate: Affiliate; onDone: () => void }) {
    const t = useT();
    const form = useForm({
        commission_kind: affiliate.commission_kind ?? '',
        commission_value:
            affiliate.commission_value === null
                ? ''
                : affiliate.commission_kind === 'percent'
                  ? String(affiliate.commission_value / 100)
                  : (affiliate.commission_value / 100).toFixed(2),
        active: affiliate.active,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            commission_kind: data.commission_kind || null,
            commission_value: data.commission_kind
                ? data.commission_kind === 'percent'
                    ? Math.round(Number(data.commission_value) * 100)
                    : toCents(data.commission_value)
                : null,
            active: data.active,
        }));
        form.put(`/admin/affiliates/${affiliate.uuid}`, { onSuccess: onDone });
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <div className="grid grid-cols-2 gap-3">
                <Field label={t('Commission')}>
                    <Select
                        value={form.data.commission_kind}
                        onChange={(e) => form.setData('commission_kind', e.target.value)}
                    >
                        <option value="">{t('Program default')}</option>
                        <option value="percent">{t('Percentage')}</option>
                        <option value="fixed">{t('Fixed per order')}</option>
                    </Select>
                </Field>
                <Field label={form.data.commission_kind === 'percent' ? t('Percent') : t('Amount')}>
                    <Input
                        inputMode="decimal"
                        disabled={!form.data.commission_kind}
                        value={form.data.commission_value}
                        onChange={(e) => form.setData('commission_value', e.target.value)}
                    />
                </Field>
            </div>
            <Checkbox
                label={t('Active')}
                checked={form.data.active}
                onChange={(value) => form.setData('active', value)}
            />
            <Button type="submit" className="w-full" disabled={form.processing}>
                {t('Save')}
            </Button>
        </form>
    );
}

function PayoutForm({ affiliate, onDone }: { affiliate: Affiliate; onDone: () => void }) {
    const t = useT();
    const money = useMoney();
    const form = useForm({ amount: (affiliate.balance / 100).toFixed(2), method: 'paypal', reference: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, amount: toCents(data.amount), reference: data.reference || null }));
        form.post(`/admin/affiliates/${affiliate.uuid}/payouts`, { onSuccess: onDone });
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <p className="text-sm text-ink-500">
                {t("Record money you've sent outside the system. Available balance: :amount.", {
                    amount: money(affiliate.balance),
                })}
            </p>
            <div className="grid grid-cols-2 gap-3">
                <Field label={t('Amount')} error={form.errors.amount}>
                    <Input
                        inputMode="decimal"
                        value={form.data.amount}
                        onChange={(e) => form.setData('amount', e.target.value)}
                    />
                </Field>
                <Field label={t('Method')}>
                    <Select value={form.data.method} onChange={(e) => form.setData('method', e.target.value)}>
                        <option value="paypal">PayPal</option>
                        <option value="bank">{t('Bank transfer')}</option>
                        <option value="other">{t('Other')}</option>
                    </Select>
                </Field>
            </div>
            <Field label={t('Reference')}>
                <Input value={form.data.reference} onChange={(e) => form.setData('reference', e.target.value)} />
            </Field>
            <Button type="submit" className="w-full" disabled={form.processing}>
                {t('Record payout')}
            </Button>
        </form>
    );
}
