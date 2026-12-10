import RichText from '@/components/RichText';
import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { type FormEvent, type ReactNode, useState } from 'react';

import { termLabel } from '@/components/PlanGrid';
import { CountrySelect, StateInput } from '@/components/RegionFields';
import TaxRows, { type TaxLine } from '@/components/TaxRows';
import { Button, Check, Checkbox, cx, Field, Input, Select, Textarea } from '@/components/ui';
import SiteLayout from '@/layouts/SiteLayout';
import { cycleMonths, isOneTime, useMoney } from '@/lib/format';
import { tk, useT } from '@/lib/i18n';
import { STATES } from '@/lib/regions';
import type { Answer, CustomField, Price, ProductOption, SharedProps, Tld } from '@/types';

type Item =
    | {
          type: 'product';
          key: string;
          product_id: number;
          cycle: string;
          options: Record<string, string>;
          domain: string | null;
          quantity: number;
          fields: Record<string, string>;
      }
    | {
          type: 'domain';
          key: string;
          name: string;
          mode: string;
          years: number;
          for_key: string | null;
          epp_code: string | null;
      };

type Line = {
    key: string;
    kind: 'product' | 'domain';
    product_id: number | null;
    title: string;
    subtitle: string | null;
    cycle: string;
    cycle_label: string;
    months: number;
    years: number;
    options: { option_id: number; name: string; label: string; amount: number }[];
    amount: number;
    setup_fee: number;
    recurring: number;
    list_amount: number | null;
    per_month: number;
    discount: number;
    domain: string | null;
    domain_mode: string | null;
    for_key: string | null;
    free: boolean;
    quantity: number;
    answers: Answer[];
};

type Priced = {
    lines: Line[];
    subtotal: number;
    savings: number;
    discount: number;
    taxes: TaxLine[];
    tax: number;
    tax_note: string | null;
    tax_inclusive: boolean;
    total: number;
    coupon: string | null;
    coupon_error: string | null;
};

type Product = {
    id: number;
    name: string;
    kind: string;
    tagline: string | null;
    features: string[];
    requires_domain: boolean;
    free_domain: boolean;
    hosting: boolean;
    delivery: string;
    quantity_limit: number;
    custom_fields: CustomField[];
    prices: Price[];
    options: ProductOption[];
};

const DOMAIN_MODES: Record<string, string> = {
    register: tk('Register'),
    transfer: tk('Transfer'),
    existing: tk('Existing'),
};

type Method = { id: string; name: string; description: string };

type Props = { cart_id: string; items: Item[]; priced: Priced; products: Product[]; tlds: Tld[]; methods: Method[] };

function Step({
    number,
    title,
    children,
    aside,
}: {
    number: number;
    title: string;
    children: ReactNode;
    aside?: ReactNode;
}) {
    return (
        <section className="rounded-2xl border border-slate-200 bg-white p-6">
            <div className="mb-5 flex items-center justify-between gap-3">
                <h2 className="flex items-center gap-3 text-lg font-bold">
                    <span className="grid size-7 place-items-center rounded-full bg-brand-600 text-sm text-white">
                        {number}
                    </span>
                    {title}
                </h2>
                {aside}
            </div>
            {children}
        </section>
    );
}

export default function Show({ cart_id, items, priced, products, tlds, methods }: Props) {
    const t = useT();
    const money = useMoney();
    const { auth } = usePage<SharedProps>().props;
    const base = `/cart/${cart_id}`;
    const update = (key: string, data: Record<string, unknown>) =>
        router.put(`${base}/items/${key}`, data as never, { preserveScroll: true });
    const remove = (key: string) => router.delete(`${base}/items/${key}`, { preserveScroll: true });

    const productItems = items.filter((item): item is Extract<Item, { type: 'product' }> => item.type === 'product');
    const standaloneDomains = priced.lines.filter((line) => line.kind === 'domain' && !line.for_key);
    let step = 0;

    if (items.length === 0) {
        return (
            <SiteLayout>
                <Head title={t('Your cart')} />
                <div className="mx-auto max-w-xl px-4 py-24 text-center">
                    <h1 className="text-3xl font-extrabold">{t('Your cart is empty')}</h1>
                    <p className="mt-3 text-ink-500">
                        {t('Pick a hosting plan, a service, or search for a domain to get started.')}
                    </p>
                    <div className="mt-8 flex justify-center gap-3">
                        <Link href="/" className="rounded-xl bg-brand-600 px-6 py-3 font-bold text-white">
                            {t('Browse plans')}
                        </Link>
                        <Link href="/domains" className="rounded-xl bg-brand-50 px-6 py-3 font-bold text-brand-700">
                            {t('Search domains')}
                        </Link>
                    </div>
                </div>
            </SiteLayout>
        );
    }

    return (
        <SiteLayout>
            <Head title={t('Checkout')} />
            <div className="bg-slate-50">
                <div className="mx-auto grid max-w-6xl gap-8 px-4 py-10 sm:px-6 lg:grid-cols-[1fr_380px]">
                    <div className="space-y-6">
                        <h1 className="text-3xl font-extrabold tracking-tight">{t('Your cart')}</h1>

                        {productItems.map((item) => {
                            const product = products.find((candidate) => candidate.id === item.product_id);
                            const line = priced.lines.find((candidate) => candidate.key === item.key);
                            if (!product || !line) return null;
                            const bundled = priced.lines.find((candidate) => candidate.for_key === item.key);

                            return (
                                <div key={item.key} className="space-y-6">
                                    <Step
                                        number={++step}
                                        title={
                                            product.prices.length > 1
                                                ? t('Choose a period for :product', { product: product.name })
                                                : product.name
                                        }
                                        aside={
                                            <button
                                                type="button"
                                                onClick={() => remove(item.key)}
                                                className="text-sm font-medium text-ink-500 hover:text-rose-600"
                                            >
                                                {t('Remove')}
                                            </button>
                                        }
                                    >
                                        <PeriodPicker
                                            product={product}
                                            selected={item.cycle}
                                            onSelect={(cycle) => update(item.key, { cycle })}
                                        />
                                        {product.quantity_limit > 1 && (
                                            <QuantityPicker
                                                value={item.quantity}
                                                limit={product.quantity_limit}
                                                onChange={(quantity) => update(item.key, { quantity })}
                                            />
                                        )}
                                    </Step>

                                    {product.options.length > 0 && (
                                        <Step
                                            number={++step}
                                            title={
                                                product.hosting ? t('Configure your server') : t('Choose your options')
                                            }
                                        >
                                            <OptionsForm
                                                oneTime={isOneTime(item.cycle)}
                                                product={product}
                                                values={item.options}
                                                onChange={(options) => update(item.key, { options })}
                                            />
                                        </Step>
                                    )}

                                    {product.requires_domain && (
                                        <Step number={++step} title={t('Connect a domain')}>
                                            <DomainPicker
                                                item={item}
                                                bundled={bundled}
                                                product={product}
                                                tlds={tlds}
                                                onSave={(data) => update(item.key, data)}
                                            />
                                        </Step>
                                    )}

                                    {product.custom_fields.length > 0 && (
                                        <Step number={++step} title={t('Tell us what you need')}>
                                            <QuestionsForm
                                                fields={product.custom_fields}
                                                values={item.fields}
                                                onSave={(fields) =>
                                                    router.put(`${base}/items/${item.key}`, { fields } as never, {
                                                        preserveScroll: true,
                                                        preserveState: true,
                                                    })
                                                }
                                            />
                                        </Step>
                                    )}
                                </div>
                            );
                        })}

                        {standaloneDomains.length > 0 && (
                            <Step number={++step} title={t('Domain registration')}>
                                <div className="divide-y divide-slate-100">
                                    {standaloneDomains.map((line) => {
                                        const item = items.find((candidate) => candidate.key === line.key);
                                        return (
                                            <div
                                                key={line.key}
                                                className="flex flex-wrap items-center justify-between gap-4 py-3 first:pt-0 last:pb-0"
                                            >
                                                <div>
                                                    <p className="font-semibold">{line.domain}</p>
                                                    <p className="text-xs text-ink-500 capitalize">
                                                        {line.domain_mode && DOMAIN_MODES[line.domain_mode]
                                                            ? t(DOMAIN_MODES[line.domain_mode])
                                                            : line.domain_mode}
                                                    </p>
                                                </div>
                                                <div className="flex items-center gap-3">
                                                    {line.domain_mode === 'transfer' && item?.type === 'domain' && (
                                                        <Input
                                                            className="h-9 w-40"
                                                            placeholder={t('EPP / auth code')}
                                                            defaultValue={item.epp_code ?? ''}
                                                            onBlur={(event) =>
                                                                event.target.value !== (item.epp_code ?? '') &&
                                                                update(line.key, { epp_code: event.target.value })
                                                            }
                                                        />
                                                    )}
                                                    <Select
                                                        className="h-9 w-28"
                                                        value={line.years}
                                                        onChange={(event) =>
                                                            update(line.key, { years: Number(event.target.value) })
                                                        }
                                                    >
                                                        {[1, 2, 3, 5, 10].map((years) => (
                                                            <option key={years} value={years}>
                                                                {years === 1
                                                                    ? t('1 year')
                                                                    : t(':count years', { count: years })}
                                                            </option>
                                                        ))}
                                                    </Select>
                                                    <span className="w-20 text-end font-semibold">
                                                        {money(line.amount)}
                                                    </span>
                                                    <button
                                                        type="button"
                                                        onClick={() => remove(line.key)}
                                                        className="text-ink-500 hover:text-rose-600"
                                                        aria-label={t('Remove')}
                                                    >
                                                        ✕
                                                    </button>
                                                </div>
                                            </div>
                                        );
                                    })}
                                </div>
                            </Step>
                        )}

                        <CheckoutForm
                            base={base}
                            methods={methods}
                            loggedIn={Boolean(auth.user)}
                            startStep={step + 1}
                            total={priced.total}
                        />
                    </div>

                    <aside className="lg:sticky lg:top-24 lg:self-start">
                        <Summary base={base} priced={priced} />
                    </aside>
                </div>
            </div>
        </SiteLayout>
    );
}

function PeriodPicker({
    product,
    selected,
    onSelect,
}: {
    product: Product;
    selected: string;
    onSelect: (cycle: string) => void;
}) {
    const t = useT();
    const money = useMoney();
    const monthly = product.prices.find((price) => price.cycle === 'monthly');

    return (
        <div className="grid gap-3 sm:grid-cols-2">
            {product.prices.map((price) => {
                const oneTime = isOneTime(price.cycle);
                const months = cycleMonths(price.cycle);
                const perMonth = Math.round(price.price / months);
                const reference = price.list_price
                    ? Math.round(price.list_price / months)
                    : monthly
                      ? monthly.renew_price
                      : null;
                const savings =
                    !oneTime && reference && reference > perMonth ? Math.round((1 - perMonth / reference) * 100) : 0;
                const active = price.cycle === selected;

                return (
                    <button
                        key={price.cycle}
                        type="button"
                        onClick={() => !active && onSelect(price.cycle)}
                        className={cx(
                            'relative rounded-xl border-2 p-4 text-start transition',
                            active ? 'border-brand-600 bg-brand-50/50' : 'border-slate-200 hover:border-brand-300',
                        )}
                    >
                        <div className="flex items-center justify-between">
                            <span className="flex items-center gap-2 font-semibold">
                                <span
                                    className={cx(
                                        'grid size-4 place-items-center rounded-full border-2',
                                        active ? 'border-brand-600' : 'border-slate-300',
                                    )}
                                >
                                    {active && <span className="size-2 rounded-full bg-brand-600" />}
                                </span>
                                {termLabel(price.cycle)}
                            </span>
                            {savings > 0 && (
                                <span className="rounded-full bg-emerald-100 px-2 py-0.5 text-xs font-bold text-emerald-700">
                                    {t('Save :percent%', { percent: savings })}
                                </span>
                            )}
                        </div>
                        <p className="mt-3 flex items-end gap-1">
                            {!oneTime && reference && reference > perMonth && (
                                <span className="mb-0.5 text-sm text-ink-500 line-through">{money(reference)}</span>
                            )}
                            {oneTime && price.list_price && price.list_price > price.price && (
                                <span className="mb-0.5 text-sm text-ink-500 line-through">
                                    {money(price.list_price)}
                                </span>
                            )}
                            <span className="text-2xl font-extrabold">{money(perMonth)}</span>
                            <span className="mb-0.5 text-sm text-ink-500">{oneTime ? t('once') : t('/mo')}</span>
                        </p>
                        <p className="mt-1 text-xs text-ink-500">
                            {oneTime ? (
                                t('Pay once · no renewals')
                            ) : (
                                <>
                                    {months > 1 ? `${t(':amount today', { amount: money(price.price) })} · ` : ''}
                                    {months > 1
                                        ? t('Renews at :price every :term', {
                                              price: money(price.renew_price),
                                              term: termLabel(price.cycle),
                                          })
                                        : t('Renews at :price/mo', { price: money(price.renew_price) })}
                                </>
                            )}
                        </p>
                        {price.setup_fee > 0 && (
                            <p className="mt-1 text-xs text-amber-700">
                                {t('+ :amount setup fee', { amount: money(price.setup_fee) })}
                            </p>
                        )}
                        {product.free_domain && months >= 12 && (
                            <p className="mt-2 flex items-center gap-1 text-xs font-semibold text-brand-700">
                                <Check /> {t('Free domain for the first year')}
                            </p>
                        )}
                    </button>
                );
            })}
        </div>
    );
}

function QuantityPicker({
    value,
    limit,
    onChange,
}: {
    value: number;
    limit: number;
    onChange: (value: number) => void;
}) {
    const t = useT();
    const set = (next: number) => {
        const clamped = Math.min(Math.max(1, next), limit);
        if (clamped !== value) onChange(clamped);
    };

    return (
        <div className="mt-5 flex items-center justify-between gap-4 border-t border-slate-100 pt-5">
            <div>
                <p className="text-sm font-semibold">{t('Quantity')}</p>
                <p className="text-xs text-ink-500">{t('Up to :limit per order. The price is per unit.', { limit })}</p>
            </div>
            <div className="flex items-center rounded-xl border border-slate-200">
                <button
                    type="button"
                    aria-label={t('Fewer')}
                    className="grid size-10 place-items-center text-lg font-bold text-ink-500 hover:text-ink-900 disabled:opacity-30"
                    disabled={value <= 1}
                    onClick={() => set(value - 1)}
                >
                    −
                </button>
                <input
                    aria-label={t('Quantity')}
                    inputMode="numeric"
                    className="h-10 w-14 border-x border-slate-200 text-center font-semibold outline-none"
                    defaultValue={value}
                    key={value}
                    onBlur={(event) => set(Number(event.target.value) || 1)}
                    onKeyDown={(event) => event.key === 'Enter' && event.currentTarget.blur()}
                />
                <button
                    type="button"
                    aria-label={t('More')}
                    className="grid size-10 place-items-center text-lg font-bold text-ink-500 hover:text-ink-900 disabled:opacity-30"
                    disabled={value >= limit}
                    onClick={() => set(value + 1)}
                >
                    +
                </button>
            </div>
        </div>
    );
}

function QuestionsForm({
    fields,
    values,
    onSave,
}: {
    fields: CustomField[];
    values: Record<string, string>;
    onSave: (values: Record<string, string>) => void;
}) {
    const t = useT();
    const [draft, setDraft] = useState<Record<string, string>>(values);
    const dirty = fields.some((field) => (draft[field.key] ?? '') !== (values[field.key] ?? ''));
    const set = (key: string, value: string) => setDraft({ ...draft, [key]: value });
    const save = () => dirty && onSave(draft);
    const commit = (key: string, value: string) => {
        const next = { ...draft, [key]: value };
        setDraft(next);
        onSave(next);
    };

    return (
        <div className="space-y-4" onBlur={save}>
            {fields.map((field) => {
                const value = draft[field.key] ?? '';
                const label = `${field.label}${field.required ? '' : ` ${t('(optional)')}`}`;

                if (field.kind === 'checkbox') {
                    return (
                        <Checkbox
                            key={field.key}
                            label={label}
                            description={field.hint ?? undefined}
                            checked={value === 'yes'}
                            onChange={(checked) => commit(field.key, checked ? 'yes' : 'no')}
                        />
                    );
                }

                return (
                    <Field key={field.key} label={label} hint={field.hint ?? undefined}>
                        {field.kind === 'textarea' ? (
                            <Textarea rows={4} value={value} onChange={(e) => set(field.key, e.target.value)} />
                        ) : field.kind === 'select' ? (
                            <Select value={value} onChange={(e) => commit(field.key, e.target.value)}>
                                <option value="">{t('Choose…')}</option>
                                {field.choices.map((choice) => (
                                    <option key={choice} value={choice}>
                                        {choice}
                                    </option>
                                ))}
                            </Select>
                        ) : (
                            <Input
                                type={field.kind === 'url' ? 'url' : field.kind === 'email' ? 'email' : 'text'}
                                placeholder={field.kind === 'url' ? 'https://' : undefined}
                                value={value}
                                onChange={(e) => set(field.key, e.target.value)}
                            />
                        )}
                    </Field>
                );
            })}
            {(dirty || Object.values(values).some(Boolean)) && (
                <p className="text-xs text-ink-500">
                    {dirty ? t('Saving when you leave the field…') : t('Answers saved.')}
                </p>
            )}
        </div>
    );
}

function OptionsForm({
    oneTime,
    product,
    values,
    onChange,
}: {
    oneTime: boolean;
    product: Product;
    values: Record<string, string>;
    onChange: (values: Record<string, string>) => void;
}) {
    const t = useT();
    const money = useMoney();
    const set = (id: number, value: string) => onChange({ ...values, [String(id)]: value });

    return (
        <div className="space-y-5">
            {product.options.map((option) => {
                const current = values[String(option.id)];
                if (option.kind === 'checkbox') {
                    const choice = option.choices[0];
                    return (
                        <Checkbox
                            key={option.id}
                            label={`${option.name}${choice && choice.monthly > 0 ? ` (+${money(choice.monthly)}${oneTime ? '' : t('/mo')})` : ''}`}
                            description={choice?.label}
                            checked={current === 'yes'}
                            onChange={(checked) => set(option.id, checked ? 'yes' : 'no')}
                        />
                    );
                }
                const selected = current ?? option.choices[0]?.value;
                return (
                    <div key={option.id}>
                        <p className="mb-2 text-sm font-semibold">{option.name}</p>
                        <div className="grid gap-2 sm:grid-cols-3">
                            {option.choices.map((choice) => (
                                <button
                                    key={choice.value}
                                    type="button"
                                    onClick={() => choice.value !== selected && set(option.id, choice.value)}
                                    className={cx(
                                        'rounded-xl border-2 px-3 py-2.5 text-start text-sm transition',
                                        choice.value === selected
                                            ? 'border-brand-600 bg-brand-50/50 font-semibold'
                                            : 'border-slate-200 hover:border-brand-300',
                                    )}
                                >
                                    {choice.label}
                                    <span className="block text-xs font-normal text-ink-500">
                                        {choice.monthly > 0
                                            ? `+${money(choice.monthly)}${oneTime ? '' : t('/mo')}`
                                            : t('Included')}
                                    </span>
                                </button>
                            ))}
                        </div>
                    </div>
                );
            })}
        </div>
    );
}

function DomainPicker({
    item,
    bundled,
    product,
    tlds,
    onSave,
}: {
    item: Extract<Item, { type: 'product' }>;
    bundled: Line | undefined;
    product: Product;
    tlds: Tld[];
    onSave: (data: Record<string, unknown>) => void;
}) {
    const t = useT();
    const money = useMoney();
    const { errors } = usePage<SharedProps>().props;
    const [mode, setMode] = useState(bundled?.domain_mode ?? (item.domain ? 'existing' : 'register'));
    const [domain, setDomain] = useState(item.domain ?? '');
    const [epp, setEpp] = useState('');
    const [editing, setEditing] = useState(!item.domain);

    if (item.domain && !editing) {
        return (
            <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl bg-brand-50/60 p-4">
                <div>
                    <p className="font-semibold">{item.domain}</p>
                    <p className="text-xs text-ink-500">
                        {bundled
                            ? bundled.free
                                ? bundled.domain_mode === 'transfer'
                                    ? t('Registration included free for transfer')
                                    : t('Registration included free for the first year')
                                : `${bundled.domain_mode === 'transfer' ? t('Transfer') : t('Registration')} · ${money(bundled.amount)}`
                            : t('Using a domain you already own — update its nameservers after activation.')}
                    </p>
                </div>
                <Button variant="secondary" size="sm" onClick={() => setEditing(true)}>
                    {t('Change')}
                </Button>
            </div>
        );
    }

    const modes = [
        {
            id: 'register',
            label: t('Register a new domain'),
            hint: product.free_domain ? t('Free for the first year on 12-month+ plans') : null,
        },
        { id: 'transfer', label: t('Transfer my domain'), hint: null },
        { id: 'existing', label: t('I already own a domain'), hint: t('Keep it at your current registrar') },
    ];

    function submit(event: FormEvent) {
        event.preventDefault();
        onSave({ domain_mode: mode, domain, epp_code: epp || null });
        setEditing(false);
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <div className="grid gap-2 sm:grid-cols-3">
                {modes.map((option) => (
                    <button
                        key={option.id}
                        type="button"
                        onClick={() => setMode(option.id)}
                        className={cx(
                            'rounded-xl border-2 p-3 text-start text-sm transition',
                            mode === option.id
                                ? 'border-brand-600 bg-brand-50/50'
                                : 'border-slate-200 hover:border-brand-300',
                        )}
                    >
                        <span className="font-semibold">{option.label}</span>
                        {option.hint && <span className="mt-0.5 block text-xs text-ink-500">{option.hint}</span>}
                    </button>
                ))}
            </div>
            <div className="flex flex-col gap-2 sm:flex-row">
                <Input
                    className="h-11 flex-1"
                    placeholder={mode === 'existing' ? 'yourdomain.com' : `yourname${tlds[0]?.tld ?? '.com'}`}
                    value={domain}
                    onChange={(event) => setDomain(event.target.value)}
                />
                {mode === 'transfer' && (
                    <Input
                        className="h-11 sm:w-44"
                        placeholder={t('EPP / auth code')}
                        value={epp}
                        onChange={(event) => setEpp(event.target.value)}
                    />
                )}
                <Button type="submit" size="lg" className="h-11">
                    {t('Use this domain')}
                </Button>
            </div>
            {errors.domain && <p className="text-sm font-medium text-rose-600">{t.message(errors.domain)}</p>}
            {mode !== 'existing' && (
                <p className="text-xs text-ink-500">
                    {t('Available extensions:')}{' '}
                    {tlds
                        .map(
                            (tld) =>
                                `${tld.tld} ${money(mode === 'transfer' ? tld.transfer_price : tld.register_price)}`,
                        )
                        .join(' · ')}
                </p>
            )}
            {item.domain && (
                <button
                    type="button"
                    onClick={() => setEditing(false)}
                    className="text-sm text-ink-500 hover:text-ink-900"
                >
                    {t('Cancel')}
                </button>
            )}
        </form>
    );
}

function CheckoutForm({
    base,
    methods,
    loggedIn,
    startStep,
    total,
}: {
    base: string;
    methods: Method[];
    loggedIn: boolean;
    startStep: number;
    total: number;
}) {
    const t = useT();
    const money = useMoney();
    const form = useForm({
        payment_method: methods[0]?.id ?? '',
        account: 'register',
        name: '',
        email: '',
        password: '',
        company: '',
        phone: '',
        country: '',
        state: '',
        tax_id: '',
        accept_terms: false,
    });

    // Taxes depend on where a new customer is, so the summary follows what they enter.
    function locate(location: { country: string; state: string; tax_id: string }) {
        router.reload({ data: location, only: ['priced'] });
    }
    function setLocation(change: Partial<{ country: string; state: string }>) {
        const next = { ...form.data, ...change };
        form.setData(next);
        locate({ country: next.country, state: next.state, tax_id: next.tax_id });
    }
    let step = startStep;

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`${base}/checkout`, { preserveScroll: true });
    }

    return (
        <form onSubmit={submit} className="space-y-6">
            {!loggedIn && (
                <Step
                    number={step++}
                    title={form.data.account === 'login' ? t('Log in to your account') : t('Create your account')}
                    aside={
                        <button
                            type="button"
                            className="text-sm font-semibold text-brand-600"
                            onClick={() =>
                                form.setData('account', form.data.account === 'login' ? 'register' : 'login')
                            }
                        >
                            {form.data.account === 'login' ? t('New customer?') : t('Already have an account?')}
                        </button>
                    }
                >
                    <div className="grid gap-4 sm:grid-cols-2">
                        {form.data.account === 'register' && (
                            <Field label={t('Full name')} error={form.errors.name} className="sm:col-span-2">
                                <Input
                                    autoComplete="name"
                                    value={form.data.name}
                                    onChange={(e) => form.setData('name', e.target.value)}
                                />
                            </Field>
                        )}
                        <Field label={t('Email')} error={form.errors.email}>
                            <Input
                                type="email"
                                autoComplete="email"
                                value={form.data.email}
                                onChange={(e) => form.setData('email', e.target.value)}
                            />
                        </Field>
                        <Field label={t('Password')} error={form.errors.password}>
                            <Input
                                type="password"
                                autoComplete={form.data.account === 'login' ? 'current-password' : 'new-password'}
                                value={form.data.password}
                                onChange={(e) => form.setData('password', e.target.value)}
                            />
                        </Field>
                        {form.data.account === 'register' && (
                            <>
                                <Field label={t('Company (optional)')}>
                                    <Input
                                        value={form.data.company}
                                        onChange={(e) => form.setData('company', e.target.value)}
                                    />
                                </Field>
                                <Field label={t('Phone')}>
                                    <Input
                                        value={form.data.phone}
                                        onChange={(e) => form.setData('phone', e.target.value)}
                                    />
                                </Field>
                                <div className={STATES[form.data.country] ? 'grid grid-cols-2 gap-3' : ''}>
                                    <Field label={t('Country')} error={form.errors.country}>
                                        <CountrySelect
                                            value={form.data.country}
                                            onChange={(country) => setLocation({ country, state: '' })}
                                        />
                                    </Field>
                                    {STATES[form.data.country] && (
                                        <Field label={t('State / province')} error={form.errors.state}>
                                            <StateInput
                                                country={form.data.country}
                                                value={form.data.state}
                                                onChange={(state) => setLocation({ state })}
                                            />
                                        </Field>
                                    )}
                                </div>
                                {form.data.company && (
                                    <Field
                                        label={t('Tax number (optional)')}
                                        error={form.errors.tax_id}
                                        hint={t('Your VAT number, GSTIN or similar, shown on your invoices.')}
                                    >
                                        <Input
                                            value={form.data.tax_id}
                                            onChange={(e) => form.setData('tax_id', e.target.value)}
                                            onBlur={() =>
                                                locate({
                                                    country: form.data.country,
                                                    state: form.data.state,
                                                    tax_id: form.data.tax_id,
                                                })
                                            }
                                        />
                                    </Field>
                                )}
                            </>
                        )}
                    </div>
                </Step>
            )}

            <Step number={step++} title={t('Payment method')}>
                {methods.length === 0 ? (
                    <p className="text-sm text-ink-500">
                        {t('No payment methods are enabled yet. Please contact us.')}
                    </p>
                ) : (
                    <div className="space-y-2">
                        {methods.map((method) => (
                            <label
                                key={method.id}
                                className={cx(
                                    'flex cursor-pointer gap-3 rounded-xl border-2 p-4 transition',
                                    form.data.payment_method === method.id
                                        ? 'border-brand-600 bg-brand-50/50'
                                        : 'border-slate-200 hover:border-brand-300',
                                )}
                            >
                                <input
                                    type="radio"
                                    name="payment_method"
                                    className="mt-1 accent-brand-600"
                                    checked={form.data.payment_method === method.id}
                                    onChange={() => form.setData('payment_method', method.id)}
                                />
                                <span>
                                    <span className="block font-semibold">{method.name}</span>
                                    <RichText compact html={method.description} className="text-ink-500" />
                                </span>
                            </label>
                        ))}
                    </div>
                )}
                {form.errors.payment_method && (
                    <p className="mt-3 text-sm font-medium text-rose-600">{t.message(form.errors.payment_method)}</p>
                )}
                {(['domain', 'fields', 'quantity'] as const).map((key) => {
                    const message = (form.errors as Record<string, string>)[key];
                    return (
                        message && (
                            <p key={key} className="mt-3 text-sm font-medium text-rose-600">
                                {t.message(message)}
                            </p>
                        )
                    );
                })}

                <div className="mt-6 border-t border-slate-100 pt-5">
                    <Checkbox
                        label={
                            <>
                                {t('I agree to the')}{' '}
                                <a href="/terms" target="_blank" className="text-brand-600 underline">
                                    {t('terms of service')}
                                </a>
                            </>
                        }
                        checked={form.data.accept_terms}
                        onChange={(value) => form.setData('accept_terms', value)}
                    />
                    {form.errors.accept_terms && (
                        <p className="mt-2 text-sm font-medium text-rose-600">{t.message(form.errors.accept_terms)}</p>
                    )}
                    <Button
                        type="submit"
                        size="lg"
                        className="mt-5 w-full"
                        disabled={form.processing || methods.length === 0}
                    >
                        {form.processing
                            ? t('Placing your order…')
                            : t('Complete order · :total', { total: money(total) })}
                    </Button>
                    <p className="mt-3 flex items-center justify-center gap-1.5 text-xs text-ink-500">
                        <svg viewBox="0 0 20 20" className="size-3.5" fill="currentColor">
                            <path
                                fillRule="evenodd"
                                d="M10 1a4.5 4.5 0 0 0-4.5 4.5V9H5a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-6a2 2 0 0 0-2-2h-.5V5.5A4.5 4.5 0 0 0 10 1Zm3 8V5.5a3 3 0 1 0-6 0V9h6Z"
                                clipRule="evenodd"
                            />
                        </svg>
                        {t('Secure checkout · 30-day money-back guarantee')}
                    </p>
                </div>
            </Step>
        </form>
    );
}

function Summary({ base, priced }: { base: string; priced: Priced }) {
    const t = useT();
    const money = useMoney();
    const coupon = useForm({ code: '' });
    const [showCoupon, setShowCoupon] = useState(false);

    return (
        <div className="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
            <h2 className="text-lg font-bold">{t('Order summary')}</h2>
            <div className="mt-5 space-y-4">
                {priced.lines.map((line) => (
                    <div key={line.key} className="text-sm">
                        <div className="flex justify-between gap-3">
                            <div>
                                <p className="font-semibold">
                                    {line.title}
                                    {line.quantity > 1 && (
                                        <span className="font-normal text-ink-500"> × {line.quantity}</span>
                                    )}
                                </p>
                                <p className="text-xs text-ink-500">
                                    {line.kind === 'domain'
                                        ? line.years === 1
                                            ? t('1 year')
                                            : t(':count years', { count: line.years })
                                        : line.cycle_label}
                                </p>
                            </div>
                            <div className="text-end">
                                {line.list_amount !== null && line.list_amount > line.amount && (
                                    <p className="text-xs text-ink-500 line-through">{money(line.list_amount)}</p>
                                )}
                                <p className="font-semibold">
                                    {line.free && line.amount === 0 ? t('Free') : money(line.amount)}
                                </p>
                            </div>
                        </div>
                        {line.options.map((option) => (
                            <div key={option.option_id} className="mt-1 flex justify-between text-xs text-ink-500">
                                <span>
                                    {option.name}: {option.label}
                                </span>
                                <span>{option.amount > 0 ? money(option.amount) : '—'}</span>
                            </div>
                        ))}
                        {line.setup_fee > 0 && (
                            <div className="mt-1 flex justify-between text-xs text-ink-500">
                                <span>{t('Setup fee')}</span>
                                <span>{money(line.setup_fee)}</span>
                            </div>
                        )}
                    </div>
                ))}
            </div>

            <div className="mt-5 space-y-2 border-t border-slate-100 pt-4 text-sm">
                <div className="flex justify-between">
                    <span className="text-ink-500">{t('Subtotal')}</span>
                    <span>{money(priced.subtotal)}</span>
                </div>
                {priced.discount > 0 && (
                    <div className="flex justify-between text-emerald-700">
                        <span>{t('Coupon :code', { code: priced.coupon ?? '' })}</span>
                        <span>-{money(priced.discount)}</span>
                    </div>
                )}
                {!priced.tax_inclusive && <TaxRows taxes={priced.taxes} inclusive={false} money={money} />}
            </div>
            <div className="mt-4 flex items-end justify-between border-t border-slate-100 pt-4">
                <span className="font-semibold">{t('Total')}</span>
                <span className="text-3xl font-extrabold">{money(priced.total)}</span>
            </div>
            {priced.tax_inclusive && (
                <div className="mt-2 space-y-1 text-xs">
                    <TaxRows taxes={priced.taxes} inclusive money={money} />
                </div>
            )}
            {priced.tax_note && <p className="mt-2 text-xs text-ink-500">{t(priced.tax_note)}</p>}
            {priced.savings + priced.discount > 0 && (
                <p className="mt-3 rounded-lg bg-emerald-50 px-3 py-2 text-center text-sm font-semibold text-emerald-700">
                    {t("You're saving :amount", { amount: money(priced.savings + priced.discount) })}
                </p>
            )}

            <div className="mt-5 border-t border-slate-100 pt-4">
                {priced.coupon && !priced.coupon_error ? (
                    <div className="flex items-center justify-between text-sm">
                        <span className="font-semibold text-emerald-700">
                            ✓ {t(':code applied', { code: priced.coupon })}
                        </span>
                        <button
                            type="button"
                            className="text-ink-500 hover:text-rose-600"
                            onClick={() => router.delete(`${base}/coupon`, { preserveScroll: true })}
                        >
                            {t('Remove')}
                        </button>
                    </div>
                ) : showCoupon || priced.coupon_error ? (
                    <form
                        onSubmit={(event) => {
                            event.preventDefault();
                            coupon.post(`${base}/coupon`, { preserveScroll: true });
                        }}
                    >
                        <div className="flex gap-2">
                            <Input
                                className="uppercase"
                                placeholder={t('Coupon code')}
                                value={coupon.data.code}
                                onChange={(e) => coupon.setData('code', e.target.value)}
                            />
                            <Button type="submit" variant="secondary" disabled={coupon.processing}>
                                {t('Apply')}
                            </Button>
                        </div>
                        {(coupon.errors.code || priced.coupon_error) && (
                            <p className="mt-2 text-xs font-medium text-rose-600">
                                {t.message(coupon.errors.code ?? priced.coupon_error)}
                            </p>
                        )}
                    </form>
                ) : (
                    <button
                        type="button"
                        className="text-sm font-semibold text-brand-600"
                        onClick={() => setShowCoupon(true)}
                    >
                        {t('Have a coupon code?')}
                    </button>
                )}
            </div>
        </div>
    );
}
