import { Head, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import {
    Button,
    Card,
    Checkbox,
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
import { bpsToPercent, cycleAdjective, formatDate, fromCents, toCents, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';

type Coupon = {
    id: number;
    uuid: string;
    code: string;
    kind: string;
    value: number;
    product_ids: number[];
    cycles: string[];
    recurring: boolean;
    new_clients_only: boolean;
    max_uses: number | null;
    uses: number;
    starts_at: string | null;
    expires_at: string | null;
    active: boolean;
};
type ProductName = { id: number; name: string };

export default function Coupons({
    coupons,
    products,
    cycles,
}: {
    coupons: Coupon[];
    products: ProductName[];
    cycles: string[];
}) {
    const t = useT();
    const money = useMoney();
    const [editing, setEditing] = useState<Coupon | 'new' | null>(null);

    return (
        <AdminLayout>
            <Head title={t('Coupons')} />
            <PageHeader
                title={t('Coupons')}
                description={t('Promo codes for the checkout.')}
                actions={<Button onClick={() => setEditing('new')}>{t('New coupon')}</Button>}
            />
            <Card>
                <Table>
                    <thead>
                        <tr>
                            <Th>{t('Code')}</Th>
                            <Th>{t('Discount')}</Th>
                            <Th>{t('Applies to')}</Th>
                            <Th>{t('Uses')}</Th>
                            <Th>{t('Expires')}</Th>
                            <Th>{t('Status')}</Th>
                            <Th />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                        {coupons.map((coupon) => (
                            <tr key={coupon.id} className="hover:bg-slate-50">
                                <Td className="font-mono font-semibold">{coupon.code}</Td>
                                <Td>
                                    {coupon.kind === 'percent' ? bpsToPercent(coupon.value) : money(coupon.value)}
                                    {coupon.recurring && <p className="text-xs text-ink-500">{t('recurring')}</p>}
                                </Td>
                                <Td className="text-xs text-ink-500">
                                    {coupon.product_ids.length
                                        ? products
                                              .filter((product) => coupon.product_ids.includes(product.id))
                                              .map((product) => product.name)
                                              .join(', ')
                                        : t('All products')}
                                    {coupon.cycles.length > 0 && <p>{coupon.cycles.map(cycleAdjective).join(', ')}</p>}
                                </Td>
                                <Td>
                                    {coupon.uses}
                                    {coupon.max_uses ? ` / ${coupon.max_uses}` : ''}
                                </Td>
                                <Td>{formatDate(coupon.expires_at)}</Td>
                                <Td>
                                    <StatusBadge status={coupon.active ? 'active' : 'draft'} />
                                </Td>
                                <Td className="text-end whitespace-nowrap">
                                    <Button variant="ghost" size="sm" onClick={() => setEditing(coupon)}>
                                        {t('Edit')}
                                    </Button>
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        onClick={() =>
                                            confirm(t('Delete :name?', { name: coupon.code })) &&
                                            router.delete(`/admin/coupons/${coupon.uuid}`)
                                        }
                                    >
                                        {t('Delete')}
                                    </Button>
                                </Td>
                            </tr>
                        ))}
                    </tbody>
                </Table>
            </Card>
            <Modal
                open={editing !== null}
                onClose={() => setEditing(null)}
                title={editing === 'new' ? t('New coupon') : t('Edit coupon')}
                wide
            >
                {editing !== null && (
                    <CouponForm
                        coupon={editing === 'new' ? null : editing}
                        products={products}
                        cycles={cycles}
                        onDone={() => setEditing(null)}
                    />
                )}
            </Modal>
        </AdminLayout>
    );
}

function CouponForm({
    coupon,
    products,
    cycles,
    onDone,
}: {
    coupon: Coupon | null;
    products: ProductName[];
    cycles: string[];
    onDone: () => void;
}) {
    const t = useT();
    const form = useForm({
        id: coupon?.id ?? null,
        code: coupon?.code ?? '',
        kind: coupon?.kind ?? 'percent',
        value: coupon ? (coupon.kind === 'percent' ? String(coupon.value / 100) : fromCents(coupon.value)) : '',
        product_ids: coupon?.product_ids ?? [],
        cycles: coupon?.cycles ?? [],
        recurring: coupon?.recurring ?? false,
        new_clients_only: coupon?.new_clients_only ?? false,
        max_uses: coupon?.max_uses ? String(coupon.max_uses) : '',
        starts_at: coupon?.starts_at ?? '',
        expires_at: coupon?.expires_at ?? '',
        active: coupon?.active ?? true,
    });
    const toggle = <T,>(list: T[], value: T) =>
        list.includes(value) ? list.filter((item) => item !== value) : [...list, value];

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            value: data.kind === 'percent' ? Math.round(Number(data.value) * 100) : toCents(data.value),
            max_uses: data.max_uses ? Number(data.max_uses) : null,
            starts_at: data.starts_at || null,
            expires_at: data.expires_at || null,
        }));
        form.post('/admin/coupons', { onSuccess: onDone });
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <div className="grid gap-3 sm:grid-cols-3">
                <Field label={t('Code')} error={form.errors.code}>
                    <Input
                        className="uppercase"
                        value={form.data.code}
                        onChange={(e) => form.setData('code', e.target.value)}
                    />
                </Field>
                <Field label={t('Type')}>
                    <Select value={form.data.kind} onChange={(e) => form.setData('kind', e.target.value)}>
                        <option value="percent">{t('Percentage')}</option>
                        <option value="fixed">{t('Fixed amount')}</option>
                    </Select>
                </Field>
                <Field
                    label={form.data.kind === 'percent' ? t('Percent off') : t('Amount off')}
                    error={form.errors.value}
                >
                    <Input
                        inputMode="decimal"
                        value={form.data.value}
                        onChange={(e) => form.setData('value', e.target.value)}
                    />
                </Field>
                <Field label={t('Max uses')} hint={t('Blank = unlimited')}>
                    <Input
                        inputMode="numeric"
                        value={form.data.max_uses}
                        onChange={(e) => form.setData('max_uses', e.target.value)}
                    />
                </Field>
                <Field label={t('Starts')}>
                    <Input
                        type="date"
                        value={form.data.starts_at}
                        onChange={(e) => form.setData('starts_at', e.target.value)}
                    />
                </Field>
                <Field label={t('Expires')}>
                    <Input
                        type="date"
                        value={form.data.expires_at}
                        onChange={(e) => form.setData('expires_at', e.target.value)}
                    />
                </Field>
            </div>
            <div>
                <p className="mb-2 text-sm font-medium">{t('Products (none selected = all)')}</p>
                <div className="flex flex-wrap gap-2">
                    {products.map((product) => (
                        <label
                            key={product.id}
                            className="flex items-center gap-1.5 rounded-full bg-slate-100 px-3 py-1 text-xs"
                        >
                            <input
                                type="checkbox"
                                className="accent-brand-600"
                                checked={form.data.product_ids.includes(product.id)}
                                onChange={() => form.setData('product_ids', toggle(form.data.product_ids, product.id))}
                            />
                            {product.name}
                        </label>
                    ))}
                </div>
            </div>
            <div>
                <p className="mb-2 text-sm font-medium">{t('Billing periods (none selected = all)')}</p>
                <div className="flex flex-wrap gap-2">
                    {cycles.map((cycle) => (
                        <label
                            key={cycle}
                            className="flex items-center gap-1.5 rounded-full bg-slate-100 px-3 py-1 text-xs"
                        >
                            <input
                                type="checkbox"
                                className="accent-brand-600"
                                checked={form.data.cycles.includes(cycle)}
                                onChange={() => form.setData('cycles', toggle(form.data.cycles, cycle))}
                            />
                            {cycleAdjective(cycle)}
                        </label>
                    ))}
                </div>
            </div>
            <div className="grid gap-3 sm:grid-cols-3">
                <Checkbox
                    label={t('Recurring')}
                    description={t('Also discount renewals')}
                    checked={form.data.recurring}
                    onChange={(value) => form.setData('recurring', value)}
                />
                <Checkbox
                    label={t('New clients only')}
                    checked={form.data.new_clients_only}
                    onChange={(value) => form.setData('new_clients_only', value)}
                />
                <Checkbox
                    label={t('Active')}
                    checked={form.data.active}
                    onChange={(value) => form.setData('active', value)}
                />
            </div>
            <Button type="submit" className="w-full" disabled={form.processing}>
                {t('Save coupon')}
            </Button>
        </form>
    );
}
