import { Head, useForm, usePage } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import { InvoicesTable } from '@/components/Tables';
import { Button, Card, Field, Input, Modal, PageHeader } from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { toCents } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { InvoiceRow, SharedProps } from '@/types';

export default function Index({ invoices }: { invoices: InvoiceRow[] }) {
    const t = useT();
    const { features } = usePage<SharedProps>().props;
    const [open, setOpen] = useState(false);
    const form = useForm({ amount: '50.00' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ amount: toCents(data.amount) }));
        form.post('/client/credit');
    }

    return (
        <ClientLayout>
            <Head title={t('Invoices')} />
            <PageHeader
                title={t('Invoices')}
                description={t('Your billing history.')}
                actions={
                    features.credit && (
                        <Button variant="secondary" onClick={() => setOpen(true)}>
                            {t('Add funds')}
                        </Button>
                    )
                }
            />
            <Card>
                <InvoicesTable invoices={invoices} base="/client" />
            </Card>
            <Modal open={open} onClose={() => setOpen(false)} title={t('Add funds to your account')}>
                <form onSubmit={submit} className="space-y-4">
                    <p className="text-sm text-ink-500">{t('Credit is applied automatically to future invoices.')}</p>
                    <Field
                        label={t('Amount')}
                        error={form.errors.amount}
                        hint={t('Between :min and :max', { min: '5.00', max: '10,000.00' })}
                    >
                        <Input
                            inputMode="decimal"
                            value={form.data.amount}
                            onChange={(e) => form.setData('amount', e.target.value)}
                        />
                    </Field>
                    <Button type="submit" className="w-full" disabled={form.processing}>
                        {t('Create invoice')}
                    </Button>
                </form>
            </Modal>
        </ClientLayout>
    );
}
