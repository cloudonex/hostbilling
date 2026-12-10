import { Head, useForm, usePage } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import { CountrySelect, StateInput } from '@/components/RegionFields';
import SettingsTabs from '@/components/SettingsTabs';
import { Button, Card, CardHeader, Checkbox, cx, Field, Input, PageHeader } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { tk, useT } from '@/lib/i18n';
import { countryName, EU_COUNTRIES, STATES } from '@/lib/regions';
import type { SharedProps } from '@/types';

type System = 'none' | 'rates' | 'eu_vat' | 'india_gst';
type Rate = { country: string; state: string; name: string; rate: number };
type Preset = { system: System; rates: Rate[] };

type Props = {
    tax: {
        system: System;
        country: string;
        state: string;
        registration_number: string;
        prices_include_tax: boolean;
        eu_oss: boolean;
        vies_check: boolean;
        rates: Rate[];
    };
    presets: Record<string, Preset>;
};

/** A rate row as typed: the percentage stays text so "9.975" can be typed a character at a time. */
type Row = { country: string; state: string; name: string; percent: string };

const SYSTEMS: { id: System; label: string; description: string }[] = [
    { id: 'none', label: tk('No tax'), description: tk('Invoices carry no tax.') },
    {
        id: 'eu_vat',
        label: tk('EU VAT'),
        description: tk(
            "Your country's VAT for local customers. Businesses elsewhere in the EU with a VAT number pay no VAT (reverse charge); consumers pay your rate, or their own country's once you're registered for the One-Stop Shop. No VAT outside the EU.",
        ),
    },
    {
        id: 'india_gst',
        label: tk('India GST'),
        description: tk(
            'CGST and SGST (or UTGST) for customers in your state, IGST for customers in other states, and no GST on exports, which invoices mark as supplied under LUT.',
        ),
    },
    {
        id: 'rates',
        label: tk('Rates by location'),
        description: tk(
            "Charge the rates below by the customer's country and state or province: Canadian GST/HST with Québec QST and provincial PST, UK VAT, US state sales tax, Australian or New Zealand GST, and others. A rate for a state replaces its country's rates; a rate with no country applies to everyone.",
        ),
    },
];

const toRow = (rate: Rate): Row => ({ ...rate, percent: String(rate.rate / 1000) });

export default function TaxSettings({ tax, presets }: Props) {
    const t = useT();
    const { locale } = usePage<SharedProps>().props;
    const form = useForm({
        system: tax.system,
        country: tax.country,
        state: tax.state,
        registration_number: tax.registration_number,
        prices_include_tax: tax.prices_include_tax,
        eu_oss: tax.eu_oss,
        vies_check: tax.vies_check,
        rows: tax.rates.map(toRow),
    });
    const { data } = form;
    const [loaded, setLoaded] = useState<string | null>(null);
    const preset = presets[data.country];
    const system = SYSTEMS.find((item) => item.id === data.system) ?? SYSTEMS[0];

    function chooseCountry(country: string) {
        const next = presets[country];
        form.setData({
            ...data,
            country,
            state: '',
            system: next ? next.system : data.system === 'none' ? 'none' : 'rates',
            rows: next ? next.rates.map(toRow) : data.rows,
        });
        setLoaded(next ? country : null);
    }

    function loadStandard() {
        if (!preset) return;
        form.setData({ ...data, system: preset.system, rows: preset.rates.map(toRow) });
        setLoaded(data.country);
    }

    function setRow(index: number, change: Partial<Row>) {
        form.setData(
            'rows',
            data.rows.map((row, at) => (at === index ? { ...row, ...change } : row)),
        );
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform(({ rows, ...rest }) => ({
            ...rest,
            rates: rows.map(({ percent, ...row }) => ({ ...row, rate: Math.round(Number(percent) * 1000) || 0 })),
        }));
        form.put('/admin/settings/tax', { preserveScroll: true });
    }

    const registrationLabel =
        data.system === 'eu_vat' || data.country === 'GB'
            ? t('VAT number')
            : data.system === 'india_gst'
              ? t('GSTIN')
              : data.country === 'CA'
                ? t('GST/HST number')
                : data.country === 'AU'
                  ? t('ABN')
                  : t('Tax registration number');
    const showStates = data.system === 'rates';
    // Errors come back keyed by the submitted field, `rates`, not the form's `rows`.
    const errors = form.errors as Record<string, string | undefined>;
    const rateErrors = Object.entries(errors)
        .filter(([key, message]) => key.startsWith('rates') && message)
        .map(([, message]) => message as string);

    return (
        <AdminLayout>
            <Head title={t('Tax')} />
            <PageHeader title={t('Settings')} />
            <SettingsTabs current="tax" />
            <p className="mb-6 text-sm text-ink-500">
                {t(
                    'Choose where your business is and the taxes you charge. New invoices and quotes use these settings; existing ones keep their taxes.',
                )}
            </p>
            <form onSubmit={submit} className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_22rem]">
                <div className="space-y-6">
                    <Card>
                        <CardHeader title={t('Your business')} />
                        <div className="grid gap-5 p-5 sm:grid-cols-2">
                            <Field label={t('Country')} error={form.errors.country}>
                                <CountrySelect value={data.country} onChange={chooseCountry} />
                            </Field>
                            <Field
                                label={t('State / province')}
                                error={form.errors.state}
                                hint={
                                    data.system === 'india_gst' ? t('Decides between CGST/SGST and IGST.') : undefined
                                }
                            >
                                <StateInput
                                    country={data.country}
                                    value={data.state}
                                    onChange={(state) => form.setData('state', state)}
                                />
                            </Field>
                            <Field
                                label={registrationLabel}
                                error={form.errors.registration_number}
                                hint={t('Printed on your invoices and quotes.')}
                                className="sm:col-span-2"
                            >
                                <Input
                                    value={data.registration_number}
                                    onChange={(e) => form.setData('registration_number', e.target.value)}
                                />
                            </Field>
                        </div>
                    </Card>

                    <Card>
                        <CardHeader title={t('Tax system')} />
                        <div className="space-y-4 p-5">
                            <div className="grid gap-2 sm:grid-cols-2">
                                {SYSTEMS.map((item) => (
                                    <label
                                        key={item.id}
                                        className={cx(
                                            'flex cursor-pointer items-center gap-3 rounded-lg border px-4 py-3 text-sm font-semibold',
                                            data.system === item.id
                                                ? 'border-brand-500 bg-brand-50 text-brand-800'
                                                : 'border-slate-200 hover:border-slate-300',
                                        )}
                                    >
                                        <input
                                            type="radio"
                                            name="system"
                                            checked={data.system === item.id}
                                            onChange={() => form.setData('system', item.id)}
                                            className="accent-brand-600"
                                        />
                                        {t(item.label)}
                                    </label>
                                ))}
                            </div>
                            <p className="text-sm text-ink-500">{t(system.description)}</p>
                            {form.errors.system && (
                                <p className="text-sm text-rose-600">{t.message(form.errors.system)}</p>
                            )}
                            {data.system === 'eu_vat' && !EU_COUNTRIES.includes(data.country) && (
                                <p className="rounded-lg bg-amber-50 px-3 py-2 text-sm text-amber-900">
                                    {t('Choose an EU country for your business to use EU VAT.')}
                                </p>
                            )}
                            {data.system !== 'none' && (
                                <div className="space-y-3 border-t border-slate-100 pt-4">
                                    <Checkbox
                                        label={t('Prices include tax')}
                                        description={t(
                                            'Your prices already contain tax, and invoices show how much of the total it is. Off: tax is added on top.',
                                        )}
                                        checked={data.prices_include_tax}
                                        onChange={(on) => form.setData('prices_include_tax', on)}
                                    />
                                    {data.system === 'eu_vat' && (
                                        <>
                                            <Checkbox
                                                label={t('Registered for the One-Stop Shop (OSS)')}
                                                description={t(
                                                    "Consumers in other EU countries pay their own country's VAT rate. Required once your sales to them pass €10,000 a year.",
                                                )}
                                                checked={data.eu_oss}
                                                onChange={(on) => form.setData('eu_oss', on)}
                                            />
                                            <Checkbox
                                                label={t('Check VAT numbers with VIES')}
                                                description={t(
                                                    "Customers' VAT numbers are confirmed with the European Commission before the reverse charge applies. When VIES is down, the number is accepted as unverified.",
                                                )}
                                                checked={data.vies_check}
                                                onChange={(on) => form.setData('vies_check', on)}
                                            />
                                        </>
                                    )}
                                </div>
                            )}
                        </div>
                    </Card>

                    {data.system !== 'none' && (
                        <Card>
                            <CardHeader
                                title={data.system === 'india_gst' ? t('GST rate') : t('Rates')}
                                description={
                                    data.system === 'eu_vat'
                                        ? t("Each EU country's standard VAT rate. Check them when rates change.")
                                        : data.system === 'india_gst'
                                          ? t('The full rate; it is split evenly into CGST and SGST within your state.')
                                          : undefined
                                }
                                actions={
                                    preset && (
                                        <Button type="button" variant="secondary" size="sm" onClick={loadStandard}>
                                            {t('Load standard rates')}
                                        </Button>
                                    )
                                }
                            />
                            {loaded && (
                                <p className="mx-5 mt-4 rounded-lg bg-emerald-50 px-3 py-2 text-sm text-emerald-800">
                                    {t('Standard rates for :country loaded. Check them, then save.', {
                                        country: countryName(loaded, locale.current),
                                    })}
                                </p>
                            )}
                            {data.country === 'US' && data.system === 'rates' && data.rows.length === 0 && (
                                <p className="mx-5 mt-4 rounded-lg bg-slate-50 px-3 py-2 text-sm text-ink-700">
                                    {t('Add a rate for each state where you collect sales tax.')}
                                </p>
                            )}
                            {rateErrors.length > 0 && (
                                <p className="mx-5 mt-4 text-sm text-rose-600">{t.message(rateErrors[0])}</p>
                            )}
                            <div className="overflow-x-auto p-5">
                                <table className="w-full text-sm">
                                    <thead>
                                        <tr className="text-start text-xs font-semibold tracking-wide text-ink-500 uppercase">
                                            {data.system !== 'india_gst' && (
                                                <th className="pb-2 text-start">{t('Country')}</th>
                                            )}
                                            {showStates && <th className="pb-2 text-start">{t('State / province')}</th>}
                                            <th className="pb-2 text-start">{t('Name')}</th>
                                            <th className="w-28 pb-2 text-start">{t('Rate (%)')}</th>
                                            <th className="w-10" />
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {data.rows.map((row, index) => (
                                            <tr key={index} className="align-top">
                                                {data.system !== 'india_gst' && (
                                                    <td className="py-1 pe-2">
                                                        <CountrySelect
                                                            value={row.country}
                                                            placeholder={t('Everyone')}
                                                            onChange={(country) =>
                                                                setRow(index, { country, state: '' })
                                                            }
                                                        />
                                                    </td>
                                                )}
                                                {showStates && (
                                                    <td className="py-1 pe-2">
                                                        {STATES[row.country] ? (
                                                            <StateInput
                                                                country={row.country}
                                                                value={row.state}
                                                                onChange={(state) => setRow(index, { state })}
                                                            />
                                                        ) : (
                                                            <Input
                                                                value={row.state}
                                                                placeholder={t('Whole country')}
                                                                onChange={(e) =>
                                                                    setRow(index, { state: e.target.value })
                                                                }
                                                            />
                                                        )}
                                                    </td>
                                                )}
                                                <td className="py-1 pe-2">
                                                    <Input
                                                        value={row.name}
                                                        onChange={(e) => setRow(index, { name: e.target.value })}
                                                    />
                                                </td>
                                                <td className="py-1 pe-2">
                                                    <Input
                                                        inputMode="decimal"
                                                        value={row.percent}
                                                        onChange={(e) => setRow(index, { percent: e.target.value })}
                                                    />
                                                </td>
                                                <td className="py-1 text-end">
                                                    <button
                                                        type="button"
                                                        aria-label={t('Remove')}
                                                        className="mt-2 text-ink-500 hover:text-rose-600"
                                                        onClick={() =>
                                                            form.setData(
                                                                'rows',
                                                                data.rows.filter((_, at) => at !== index),
                                                            )
                                                        }
                                                    >
                                                        ✕
                                                    </button>
                                                </td>
                                            </tr>
                                        ))}
                                    </tbody>
                                </table>
                                {(data.system !== 'india_gst' || data.rows.length === 0) && (
                                    <Button
                                        type="button"
                                        variant="secondary"
                                        size="sm"
                                        className="mt-3"
                                        onClick={() =>
                                            form.setData('rows', [
                                                ...data.rows,
                                                {
                                                    country: data.system === 'india_gst' ? 'IN' : data.country,
                                                    state: '',
                                                    name:
                                                        data.system === 'india_gst'
                                                            ? 'GST'
                                                            : (data.rows[0]?.name ?? ''),
                                                    percent: '',
                                                },
                                            ])
                                        }
                                    >
                                        {t('Add rate')}
                                    </Button>
                                )}
                            </div>
                        </Card>
                    )}
                </div>

                <div className="space-y-6">
                    <Card className="p-5">
                        <p className="text-sm font-semibold">{t('How clients are taxed')}</p>
                        <ul className="mt-2 list-disc space-y-1.5 ps-5 text-sm text-ink-500">
                            <li>{t("By the country and state or province on the client's account.")}</li>
                            <li>{t('Clients without a country are taxed as if they were in your country.')}</li>
                            <li>{t('Clients can add a VAT number, GSTIN or similar to their account.')}</li>
                            <li>{t("Mark a client tax exempt on their page and they're never charged tax.")}</li>
                            <li>
                                {t(
                                    'Adding funds to account credit is never taxed; tax is charged when the credit is spent.',
                                )}
                            </li>
                        </ul>
                    </Card>
                    <Button type="submit" className="w-full" disabled={form.processing}>
                        {t('Save tax settings')}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}
