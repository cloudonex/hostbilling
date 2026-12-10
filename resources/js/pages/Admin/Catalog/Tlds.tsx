import { Head, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import { Button, Card, Checkbox, Field, Input, Modal, PageHeader, StatusBadge, Table, Td, Th } from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { fromCents, toCents, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Tld } from '@/types';

export default function Tlds({ tlds }: { tlds: Tld[] }) {
    const t = useT();
    const money = useMoney();
    const [editing, setEditing] = useState<Tld | 'new' | null>(null);

    return (
        <AdminLayout>
            <Head title={t('Domain pricing')} />
            <PageHeader
                title={t('Domain pricing')}
                description={t('Yearly prices per extension.')}
                actions={<Button onClick={() => setEditing('new')}>{t('Add extension')}</Button>}
            />
            <Card>
                <Table>
                    <thead>
                        <tr>
                            <Th>{t('Extension')}</Th>
                            <Th>{t('Register')}</Th>
                            <Th>{t('Transfer')}</Th>
                            <Th>{t('Renew')}</Th>
                            <Th>{t('Registrar')}</Th>
                            <Th>{t('Status')}</Th>
                            <Th />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                        {tlds.map((tld) => (
                            <tr key={tld.id} className="hover:bg-slate-50">
                                <Td className="font-semibold">
                                    {tld.tld} {tld.featured && <span className="ms-1 text-xs text-brand-600">★</span>}
                                </Td>
                                <Td>{money(tld.register_price)}</Td>
                                <Td>{money(tld.transfer_price)}</Td>
                                <Td>{money(tld.renew_price)}</Td>
                                <Td className="capitalize">{tld.registrar}</Td>
                                <Td>
                                    <StatusBadge status={tld.enabled ? 'active' : 'draft'} />
                                </Td>
                                <Td className="text-end whitespace-nowrap">
                                    <Button variant="ghost" size="sm" onClick={() => setEditing(tld)}>
                                        {t('Edit')}
                                    </Button>
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        onClick={() =>
                                            confirm(t('Remove :tld?', { tld: tld.tld })) &&
                                            router.delete(`/admin/tlds/${tld.uuid}`)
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
                title={editing === 'new' ? t('Add extension') : t('Edit extension')}
            >
                {editing !== null && (
                    <TldForm tld={editing === 'new' ? null : editing} onDone={() => setEditing(null)} />
                )}
            </Modal>
        </AdminLayout>
    );
}

function TldForm({ tld, onDone }: { tld: Tld | null; onDone: () => void }) {
    const t = useT();
    const form = useForm({
        tld: tld?.tld ?? '',
        register_price: fromCents(tld?.register_price ?? null),
        transfer_price: fromCents(tld?.transfer_price ?? null),
        renew_price: fromCents(tld?.renew_price ?? null),
        registrar: tld?.registrar ?? 'manual',
        epp_required: tld?.epp_required ?? true,
        featured: tld?.featured ?? false,
        enabled: tld?.enabled ?? true,
        sort: String(tld?.sort ?? 0),
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            register_price: toCents(data.register_price),
            transfer_price: toCents(data.transfer_price),
            renew_price: toCents(data.renew_price),
            sort: Number(data.sort) || 0,
        }));
        form.post('/admin/tlds', { onSuccess: onDone });
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <div className="grid grid-cols-2 gap-3">
                <Field label={t('Extension')} error={form.errors.tld}>
                    <Input
                        placeholder=".com"
                        disabled={Boolean(tld)}
                        value={form.data.tld}
                        onChange={(e) => form.setData('tld', e.target.value)}
                    />
                </Field>
                <Field label={t('Registrar')} error={form.errors.registrar}>
                    <Input value={form.data.registrar} onChange={(e) => form.setData('registrar', e.target.value)} />
                </Field>
                <Field label={t('Register (1 yr)')}>
                    <Input
                        inputMode="decimal"
                        value={form.data.register_price}
                        onChange={(e) => form.setData('register_price', e.target.value)}
                    />
                </Field>
                <Field label={t('Transfer')}>
                    <Input
                        inputMode="decimal"
                        value={form.data.transfer_price}
                        onChange={(e) => form.setData('transfer_price', e.target.value)}
                    />
                </Field>
                <Field label={t('Renew (1 yr)')}>
                    <Input
                        inputMode="decimal"
                        value={form.data.renew_price}
                        onChange={(e) => form.setData('renew_price', e.target.value)}
                    />
                </Field>
                <Field label={t('Sort')}>
                    <Input
                        inputMode="numeric"
                        value={form.data.sort}
                        onChange={(e) => form.setData('sort', e.target.value)}
                    />
                </Field>
            </div>
            <Checkbox
                label={t('Transfers need an EPP code')}
                checked={form.data.epp_required}
                onChange={(value) => form.setData('epp_required', value)}
            />
            <Checkbox
                label={t('Featured on the home page')}
                checked={form.data.featured}
                onChange={(value) => form.setData('featured', value)}
            />
            <Checkbox
                label={t('Enabled')}
                checked={form.data.enabled}
                onChange={(value) => form.setData('enabled', value)}
            />
            <Button type="submit" className="w-full" disabled={form.processing}>
                {t('Save')}
            </Button>
        </form>
    );
}
