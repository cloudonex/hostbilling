import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import CopyField from '@/components/CopyField';
import { Button, Card, CardHeader, Checkbox, Input, PageHeader, StatusBadge } from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { cycleAdjective, formatDate, useMoney } from '@/lib/format';
import { tk, useT } from '@/lib/i18n';
import type { Domain } from '@/types';

const KINDS: Record<string, string> = { register: tk('Register'), transfer: tk('Transfer'), existing: tk('Existing') };

export default function Show({ domain, epp_code }: { domain: Domain; epp_code: string | null }) {
    const t = useT();
    const money = useMoney();
    const padded = [...domain.nameservers, '', '', '', '', ''].slice(0, Math.max(4, domain.nameservers.length));
    const form = useForm({ nameservers: padded, auto_renew: domain.auto_renew });
    const errors = form.errors as Record<string, string>;
    const days = domain.expiry_date
        ? Math.ceil((new Date(`${domain.expiry_date}T00:00:00Z`).getTime() - Date.now()) / 86_400_000)
        : null;

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put(`/client/domains/${domain.uuid}`, { preserveScroll: true });
    }

    return (
        <ClientLayout>
            <Head title={domain.name} />
            <Link href="/client/domains" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                <span className="inline-block rtl:-scale-x-100">←</span> {t('Domains')}
            </Link>
            <PageHeader
                title={
                    <span className="flex items-center gap-3">
                        {domain.name} <StatusBadge status={domain.status} />
                    </span>
                }
                description={
                    days !== null
                        ? days >= 0
                            ? days === 1
                                ? t('Expires in 1 day')
                                : t('Expires in :days days', { days })
                            : -days === 1
                              ? t('Expired 1 day ago')
                              : t('Expired :days days ago', { days: -days })
                        : undefined
                }
            />

            <div className="grid gap-6 lg:grid-cols-3">
                <form onSubmit={submit} className="lg:col-span-2">
                    <Card>
                        <CardHeader
                            title={t('Nameservers')}
                            description={t('Point your domain at your hosting provider.')}
                        />
                        <div className="grid gap-3 p-5 sm:grid-cols-2">
                            {form.data.nameservers.map((ns, index) => (
                                <Input
                                    key={index}
                                    placeholder={`ns${index + 1}.example.com`}
                                    value={ns}
                                    onChange={(e) =>
                                        form.setData(
                                            'nameservers',
                                            form.data.nameservers.map((value, i) =>
                                                i === index ? e.target.value : value,
                                            ),
                                        )
                                    }
                                />
                            ))}
                            {errors.nameservers && (
                                <p className="text-sm font-medium text-rose-600 sm:col-span-2">
                                    {t.message(errors.nameservers)}
                                </p>
                            )}
                        </div>
                        <div className="flex items-center justify-between gap-4 border-t border-slate-100 p-5">
                            <Checkbox
                                label={t('Auto-renew')}
                                description={t('Generate a renewal invoice before the domain expires.')}
                                checked={form.data.auto_renew}
                                onChange={(value) => form.setData('auto_renew', value)}
                            />
                            <Button type="submit" disabled={form.processing}>
                                {t('Save changes')}
                            </Button>
                        </div>
                    </Card>
                </form>

                <div className="space-y-6">
                    <Card className="p-5">
                        <dl className="space-y-3 text-sm">
                            {[
                                [t('Type'), KINDS[domain.kind] ? t(KINDS[domain.kind]) : domain.kind],
                                [t('Registered'), formatDate(domain.registration_date)],
                                [t('Expires'), formatDate(domain.expiry_date)],
                                [t('Next due'), formatDate(domain.next_due_date)],
                                [
                                    t('Renewal'),
                                    `${money(domain.recurring_amount)} ${cycleAdjective(domain.billing_cycle).toLowerCase()}`,
                                ],
                                [t('WHOIS privacy'), domain.privacy ? t('On') : t('Off')],
                            ].map(([label, value]) => (
                                <div key={label} className="flex justify-between gap-3">
                                    <dt className="text-ink-500">{label}</dt>
                                    <dd className="font-medium capitalize">{value}</dd>
                                </div>
                            ))}
                        </dl>
                    </Card>
                    {epp_code && (
                        <Card className="p-5">
                            <CopyField label={t('Transfer (EPP) code')} value={epp_code} secret />
                        </Card>
                    )}
                </div>
            </div>
        </ClientLayout>
    );
}
