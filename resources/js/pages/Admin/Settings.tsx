import { Head, useForm } from '@inertiajs/react';
import { type FormEvent, type ReactNode, useEffect, useState } from 'react';

import CopyField from '@/components/CopyField';
import MarkdownEditor from '@/components/MarkdownEditor';
import SettingsTabs, { SETTINGS_TABS, type SettingsTab } from '@/components/SettingsTabs';
import { Button, Card, CardHeader, Checkbox, Field, Input, PageHeader, Select, Textarea } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';

type Settings = {
    company_name: string;
    company_email: string;
    company_address: string;
    currency: string;
    currency_symbol: string;
    tax_name: string;
    tax_rate: number;
    invoice_prefix: string;
    order_prefix: string;
    quote_prefix: string;
    invoice_due_days: number;
    invoice_generate_days: number;
    suspend_after_days: number;
    terminate_after_days: number;
    stripe_enabled: boolean;
    stripe_publishable_key: string;
    paypal_enabled: boolean;
    paypal_client_id: string;
    paypal_sandbox: boolean;
    manual_enabled: boolean;
    manual_title: string;
    manual_instructions: string;
    affiliate_enabled: boolean;
    affiliate_commission_kind: string;
    affiliate_commission_value: number;
    affiliate_payout_minimum: number;
    domain_monthly_billing: boolean;
    default_nameservers: string[];
};

type FormTab = Exclude<SettingsTab, 'languages'>;

/** Which tab holds each field, so a refused save can open the tab with the problem. */
const FIELD_TABS: Record<string, FormTab> = {
    company_name: 'general',
    company_email: 'general',
    company_address: 'general',
    stripe_secret_key: 'payments',
    paypal_secret: 'payments',
};

function tabOf(errorKey: string): FormTab {
    const field = errorKey.replace(/^settings\./, '').split('.')[0];
    if (FIELD_TABS[field]) return FIELD_TABS[field];
    if (/^(stripe|paypal|manual)_/.test(field)) return 'payments';
    if (field.startsWith('affiliate_')) return 'affiliates';
    if (field.startsWith('domain_') || field === 'default_nameservers') return 'domains';
    return 'billing';
}

function isFormTab(value: string | null): value is FormTab {
    return SETTINGS_TABS.some((tab) => tab.id === value && tab.id !== 'languages');
}

function Section({ title, description, children }: { title: string; description?: string; children: ReactNode }) {
    return (
        <Card>
            <CardHeader title={title} description={description} />
            <div className="grid gap-4 p-5 sm:grid-cols-2">{children}</div>
        </Card>
    );
}

export default function SettingsPage({
    settings,
    configured,
    webhook_url,
}: {
    settings: Settings;
    configured: { stripe_secret_key: boolean; paypal_secret: boolean };
    webhook_url: string;
}) {
    const t = useT();
    const form = useForm({ settings, stripe_secret_key: '', paypal_secret: '' });
    const s = form.data.settings;
    const set = <K extends keyof Settings>(key: K, value: Settings[K]) =>
        form.setData('settings', { ...form.data.settings, [key]: value });
    const errors = form.errors as Record<string, string>;
    const err = (key: keyof Settings) => errors[`settings.${key}`];
    const money = (cents: number) => (cents / 100).toFixed(2);
    const cents = (value: string) => Math.round(Number(value) * 100) || 0;
    const [tab, setTab] = useState<FormTab>('general');
    const flagged = [...new Set(Object.keys(errors).map(tabOf))];

    useEffect(() => {
        const wanted = new URLSearchParams(window.location.search).get('tab');
        if (isFormTab(wanted)) setTab(wanted);
    }, []);

    function select(next: SettingsTab) {
        if (next === 'languages') return;
        setTab(next);
        const url = new URL(window.location.href);
        url.searchParams.set('tab', next);
        window.history.replaceState(window.history.state, '', url);
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            settings: {
                ...data.settings,
                default_nameservers: data.settings.default_nameservers.map((ns) => ns.trim()).filter(Boolean),
            },
            stripe_secret_key: data.stripe_secret_key || null,
            paypal_secret: data.paypal_secret || null,
        }));
        form.put('/admin/settings', {
            preserveScroll: true,
            onSuccess: () => form.setData((data) => ({ ...data, stripe_secret_key: '', paypal_secret: '' })),
            onError: (refused) => {
                const tabs = Object.keys(refused).map(tabOf);
                if (tabs.length > 0 && !tabs.includes(tab)) select(tabs[0]);
            },
        });
    }

    const text = (key: keyof Settings, label: string, hint?: string) => (
        <Field label={label} hint={hint} error={err(key)}>
            <Input value={String(s[key])} onChange={(e) => set(key, e.target.value as never)} />
        </Field>
    );
    const number = (key: keyof Settings, label: string, hint?: string) => (
        <Field label={label} hint={hint} error={err(key)}>
            <Input
                inputMode="numeric"
                value={String(s[key])}
                onChange={(e) => set(key, (Number(e.target.value) || 0) as never)}
            />
        </Field>
    );

    return (
        <AdminLayout>
            <Head title={t('Settings')} />
            <PageHeader title={t('Settings')} />
            <SettingsTabs current={tab} onSelect={select} flagged={flagged} />
            <form onSubmit={submit} className="space-y-6">
                {tab === 'general' && (
                    <Section title={t('Company')} description={t('Shown on invoices and emails.')}>
                        {text('company_name', t('Company name'))}
                        {text('company_email', t('Billing email'))}
                        <Field label={t('Address')} className="sm:col-span-2">
                            <Textarea
                                rows={3}
                                value={s.company_address}
                                onChange={(e) => set('company_address', e.target.value)}
                            />
                        </Field>
                    </Section>
                )}

                {tab === 'billing' && (
                    <>
                        <Section title={t('Currency and tax')}>
                            {text('currency', t('Currency code'), t('e.g. USD'))}
                            {text('currency_symbol', t('Currency symbol'))}
                            {text('tax_name', t('Tax name'), t('e.g. VAT'))}
                            <Field label={t('Tax rate (%)')} error={err('tax_rate')}>
                                <Input
                                    inputMode="decimal"
                                    value={String(s.tax_rate / 100)}
                                    onChange={(e) => set('tax_rate', Math.round(Number(e.target.value) * 100) || 0)}
                                />
                            </Field>
                        </Section>
                        <Section title={t('Numbering')} description={t('Put in front of every new number.')}>
                            {text('invoice_prefix', t('Invoice number prefix'))}
                            {text('order_prefix', t('Order number prefix'))}
                            {text('quote_prefix', t('Quote number prefix'))}
                        </Section>
                        <Section
                            title={t('Invoicing and overdue services')}
                            description={t('When renewal invoices are made, and what happens to services left unpaid.')}
                        >
                            {number('invoice_due_days', t('Invoice due after (days)'))}
                            {number('invoice_generate_days', t('Generate renewals (days before due)'))}
                            {number('suspend_after_days', t('Suspend after overdue (days)'))}
                            {number('terminate_after_days', t('Terminate after overdue (days)'))}
                        </Section>
                    </>
                )}

                {tab === 'payments' && (
                    <>
                        <Section title="Stripe" description={t('Card payments via Stripe Checkout.')}>
                            <div className="sm:col-span-2">
                                <Checkbox
                                    label={t('Enable Stripe')}
                                    checked={s.stripe_enabled}
                                    onChange={(value) => set('stripe_enabled', value)}
                                />
                            </div>
                            {text('stripe_publishable_key', t('Publishable key'))}
                            <Field
                                label={t('Secret key')}
                                hint={
                                    configured.stripe_secret_key
                                        ? t('A key is saved. Enter a new one to replace it.')
                                        : t('Not set. Stored encrypted.')
                                }
                            >
                                <Input
                                    type="password"
                                    autoComplete="off"
                                    value={form.data.stripe_secret_key}
                                    onChange={(e) => form.setData('stripe_secret_key', e.target.value)}
                                />
                            </Field>
                            <div className="sm:col-span-2">
                                <CopyField
                                    label={t('Webhook endpoint (event: :event)', {
                                        event: 'checkout.session.completed',
                                    })}
                                    value={webhook_url}
                                />
                            </div>
                        </Section>

                        <Section title="PayPal">
                            <div className="flex gap-6 sm:col-span-2">
                                <Checkbox
                                    label={t('Enable PayPal')}
                                    checked={s.paypal_enabled}
                                    onChange={(value) => set('paypal_enabled', value)}
                                />
                                <Checkbox
                                    label={t('Sandbox mode')}
                                    checked={s.paypal_sandbox}
                                    onChange={(value) => set('paypal_sandbox', value)}
                                />
                            </div>
                            {text('paypal_client_id', t('Client ID'))}
                            <Field
                                label={t('Client secret')}
                                hint={
                                    configured.paypal_secret
                                        ? t('A secret is saved. Enter a new one to replace it.')
                                        : t('Not set. Stored encrypted.')
                                }
                            >
                                <Input
                                    type="password"
                                    autoComplete="off"
                                    value={form.data.paypal_secret}
                                    onChange={(e) => form.setData('paypal_secret', e.target.value)}
                                />
                            </Field>
                        </Section>

                        <Section
                            title={t('Manual payment')}
                            description={t('Bank transfer or any offline method. Record payments on the invoice.')}
                        >
                            <div className="sm:col-span-2">
                                <Checkbox
                                    label={t('Enable manual payment')}
                                    checked={s.manual_enabled}
                                    onChange={(value) => set('manual_enabled', value)}
                                />
                            </div>
                            {text('manual_title', t('Title shown at checkout'))}
                            <Field group label={t('Instructions')} className="sm:col-span-2">
                                <MarkdownEditor
                                    compact
                                    value={s.manual_instructions}
                                    onChange={(value) => set('manual_instructions', value)}
                                />
                            </Field>
                        </Section>
                    </>
                )}

                {tab === 'affiliates' && (
                    <Section title={t('Affiliate program')}>
                        <div className="sm:col-span-2">
                            <Checkbox
                                label={t('Enable affiliates')}
                                checked={s.affiliate_enabled}
                                onChange={(value) => set('affiliate_enabled', value)}
                            />
                        </div>
                        <Field label={t('Commission type')}>
                            <Select
                                value={s.affiliate_commission_kind}
                                onChange={(e) => set('affiliate_commission_kind', e.target.value)}
                            >
                                <option value="percent">{t('Percentage of first payment')}</option>
                                <option value="fixed">{t('Fixed amount per order')}</option>
                            </Select>
                        </Field>
                        <Field
                            label={
                                s.affiliate_commission_kind === 'percent' ? t('Commission (%)') : t('Commission amount')
                            }
                        >
                            <Input
                                inputMode="decimal"
                                value={
                                    s.affiliate_commission_kind === 'percent'
                                        ? String(s.affiliate_commission_value / 100)
                                        : money(s.affiliate_commission_value)
                                }
                                onChange={(e) => set('affiliate_commission_value', cents(e.target.value))}
                            />
                        </Field>
                        <Field label={t('Minimum withdrawal')}>
                            <Input
                                inputMode="decimal"
                                value={money(s.affiliate_payout_minimum)}
                                onChange={(e) => set('affiliate_payout_minimum', cents(e.target.value))}
                            />
                        </Field>
                    </Section>
                )}

                {tab === 'domains' && (
                    <Section title={t('Domains')}>
                        <div className="sm:col-span-2">
                            <Checkbox
                                label={t('Allow monthly billing for domains')}
                                description={t('Lets you set domains to bill monthly instead of yearly.')}
                                checked={s.domain_monthly_billing}
                                onChange={(value) => set('domain_monthly_billing', value)}
                            />
                        </div>
                        {[0, 1, 2, 3].map((index) => (
                            <Field key={index} label={t('Default nameserver :number', { number: index + 1 })}>
                                <Input
                                    value={s.default_nameservers[index] ?? ''}
                                    onChange={(e) => {
                                        const next = [...s.default_nameservers];
                                        next[index] = e.target.value;
                                        set('default_nameservers', next);
                                    }}
                                />
                            </Field>
                        ))}
                    </Section>
                )}

                <div className="sticky bottom-4 flex justify-end">
                    <Button type="submit" size="lg" className="shadow-lg" disabled={form.processing}>
                        {t('Save settings')}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}
