import { Head, Link, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import CopyField from '@/components/CopyField';
import RichText from '@/components/RichText';
import { InvoicesTable } from '@/components/Tables';
import {
    Button,
    ButtonLink,
    Card,
    CardHeader,
    Check,
    Field,
    Modal,
    PageHeader,
    StatusBadge,
    Textarea,
} from '@/components/ui';
import ClientLayout from '@/layouts/ClientLayout';
import { formatDate, formatDateTime, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { InvoiceRow, Service } from '@/types';

type HostingAccess = {
    username: string | null;
    password: string | null;
    ip: string | null;
    hostname: string | null;
    panel_url: string | null;
    nameservers: string[];
    details: string | null;
    /** For a service hosted on Aeflow. */
    application?: {
        state: 'deploying' | 'live' | 'paused' | 'failed' | 'unknown';
        welcome: { label: string; url: string } | null;
    } | null;
};

type DeliveryAccess = {
    license_keys: string[];
    download: string | null;
    instructions: string | null;
    details: string | null;
};

type Props = {
    service: Service;
    product: { name: string; kind: string; features: string[]; hosting: boolean };
    access: HostingAccess | DeliveryAccess | null;
    invoices: InvoiceRow[];
    cycle_label: string;
    recurring: boolean;
};

export default function Show({ service, product, access, invoices, cycle_label, recurring }: Props) {
    const t = useT();
    const hosting = product.hosting;
    const hostingAccess = hosting ? (access as HostingAccess | null) : null;
    const delivery = hosting ? null : (access as DeliveryAccess | null);
    const money = useMoney();
    const [cancelling, setCancelling] = useState(false);
    const form = useForm({ reason: '' });

    function cancel(event: FormEvent) {
        event.preventDefault();
        form.post(`/client/services/${service.uuid}/cancellation`, { onSuccess: () => setCancelling(false) });
    }

    return (
        <ClientLayout>
            <Head title={product.name} />
            <Link href="/client/services" className="text-sm font-medium text-ink-500 hover:text-ink-900">
                <span className="inline-block rtl:-scale-x-100">←</span> {t('Services')}
            </Link>
            <PageHeader
                title={
                    <span className="flex items-center gap-3">
                        {product.name} <StatusBadge status={service.status} />
                    </span>
                }
                description={service.domain ?? t('Service #:id', { id: service.id })}
                actions={
                    hostingAccess?.application?.state === 'live' && service.domain ? (
                        <ButtonLink href={`https://${service.domain}`}>{t('Open site')}</ButtonLink>
                    ) : hostingAccess?.panel_url ? (
                        <ButtonLink href={hostingAccess.panel_url}>{t('Open control panel')}</ButtonLink>
                    ) : (
                        delivery?.download && (
                            <a
                                href={delivery.download}
                                className="inline-flex h-10 items-center rounded-xl bg-brand-600 px-4 text-sm font-semibold text-white hover:bg-brand-700"
                            >
                                {t('Download')}
                            </a>
                        )
                    )
                }
            />

            {service.status === 'pending' && (
                <div className="mb-6 rounded-2xl border border-sky-200 bg-sky-50 px-5 py-4 text-sm text-sky-900">
                    {hosting
                        ? t(
                              "We're setting up your service. You'll receive an email with your login details as soon as it's ready — usually within a few minutes once the invoice is paid.",
                          )
                        : t("We've got your order. We'll email you as soon as it's ready, once the invoice is paid.")}
                </div>
            )}
            {service.status === 'suspended' && (
                <div className="mb-6 rounded-2xl border border-orange-200 bg-orange-50 px-5 py-4 text-sm text-orange-900">
                    {service.suspend_reason
                        ? t('This service is suspended: :reason', { reason: service.suspend_reason })
                        : t('This service is suspended.')}{' '}
                    {t('Pay any outstanding invoices to restore it.')}
                </div>
            )}
            {service.cancel_requested_at && (
                <div className="mb-6 rounded-2xl border border-slate-200 bg-slate-50 px-5 py-4 text-sm">
                    {t('Cancellation requested on :date.', { date: formatDateTime(service.cancel_requested_at) })}{' '}
                    {recurring
                        ? t('The service will be removed at the end of the billing period.')
                        : t("We'll be in touch about your request.")}
                </div>
            )}

            <div className="grid gap-6 lg:grid-cols-3">
                <div className="space-y-6 lg:col-span-2">
                    {service.custom_fields.length > 0 && (
                        <Card>
                            <CardHeader title={t('Your order details')} />
                            <dl className="divide-y divide-slate-100">
                                {service.custom_fields.map((answer) => (
                                    <div key={answer.label} className="grid gap-1 px-5 py-3 text-sm sm:grid-cols-3">
                                        <dt className="font-medium text-ink-500">{answer.label}</dt>
                                        <dd className="whitespace-pre-wrap sm:col-span-2">{answer.value}</dd>
                                    </div>
                                ))}
                            </dl>
                        </Card>
                    )}

                    {delivery &&
                        (delivery.license_keys.length > 0 ||
                            delivery.download ||
                            delivery.instructions ||
                            delivery.details) && (
                            <Card>
                                <CardHeader
                                    title={t('Your purchase')}
                                    description={t('Everything you need to start using it.')}
                                />
                                {delivery.license_keys.length > 0 && (
                                    <div className="grid gap-4 p-5 sm:grid-cols-2">
                                        {delivery.license_keys.map((key, index) => (
                                            <CopyField
                                                key={key}
                                                label={
                                                    delivery.license_keys.length > 1
                                                        ? t('Licence key :number', { number: index + 1 })
                                                        : t('Licence key')
                                                }
                                                value={key}
                                                secret
                                            />
                                        ))}
                                    </div>
                                )}
                                {delivery.download && (
                                    <div className="flex items-center justify-between gap-4 border-t border-slate-100 p-5">
                                        <p className="text-sm text-ink-500">{t('Your download is ready.')}</p>
                                        <a
                                            href={delivery.download}
                                            className="text-sm font-semibold text-brand-600 hover:text-brand-700"
                                        >
                                            {t('Download →')}
                                        </a>
                                    </div>
                                )}
                                {delivery.instructions && (
                                    <div className="border-t border-slate-100 p-5">
                                        <RichText compact html={delivery.instructions} />
                                    </div>
                                )}
                                {delivery.details?.trim() && (
                                    <div className="border-t border-slate-100 p-5">
                                        <p className="text-sm whitespace-pre-line">{delivery.details}</p>
                                    </div>
                                )}
                            </Card>
                        )}

                    {hostingAccess?.application && <ApplicationStatus application={hostingAccess.application} />}
                    {hostingAccess && (
                        <Card>
                            <CardHeader
                                title={t('Access details')}
                                description={t('Keep these safe — anyone with them can manage your service.')}
                            />
                            <div className="grid gap-4 p-5 sm:grid-cols-2">
                                <CopyField label={t('Hostname')} value={hostingAccess.hostname} />
                                <CopyField label={t('IP address')} value={hostingAccess.ip} />
                                <CopyField label={t('Username')} value={hostingAccess.username} />
                                <CopyField label={t('Password')} value={hostingAccess.password} secret />
                                {hostingAccess.nameservers.map((ns, index) => (
                                    <CopyField
                                        key={ns}
                                        label={t('Nameserver :number', { number: index + 1 })}
                                        value={ns}
                                    />
                                ))}
                            </div>
                            {hostingAccess.details && (
                                <div className="border-t border-slate-100 p-5">
                                    <p className="text-xs font-semibold tracking-wide text-ink-500 uppercase">
                                        {t('Additional information')}
                                    </p>
                                    <p className="mt-2 text-sm whitespace-pre-line">{hostingAccess.details}</p>
                                </div>
                            )}
                        </Card>
                    )}

                    <Card>
                        <CardHeader title={t('Invoices')} />
                        <InvoicesTable invoices={invoices} base="/client" />
                    </Card>
                </div>

                <div className="space-y-6">
                    <Card className="p-5">
                        <dl className="space-y-3 text-sm">
                            {(recurring
                                ? [
                                      [t('Billing cycle'), cycle_label],
                                      [t('Recurring amount'), money(service.recurring_amount)],
                                      [t('First payment'), money(service.first_amount)],
                                      [t('Registered'), formatDate(service.registration_date)],
                                      [t('Next due date'), formatDate(service.next_due_date)],
                                  ]
                                : [
                                      [t('Billing'), t('One-time')],
                                      [t('Paid'), money(service.first_amount)],
                                      [t('Ordered'), formatDate(service.registration_date)],
                                  ]
                            )
                                .concat(service.quantity > 1 ? [[t('Quantity'), String(service.quantity)]] : [])
                                .map(([label, value]) => (
                                    <div key={label} className="flex justify-between gap-3">
                                        <dt className="text-ink-500">{label}</dt>
                                        <dd className="font-medium">{value}</dd>
                                    </div>
                                ))}
                        </dl>
                    </Card>
                    {product.features.length > 0 && (
                        <Card className="p-5">
                            <p className="text-sm font-semibold">
                                {hosting ? t('Plan features') : t("What's included")}
                            </p>
                            <ul className="mt-3 space-y-2 text-sm">
                                {product.features.map((feature) => (
                                    <li key={feature} className="flex gap-2">
                                        <Check className="mt-0.5 text-brand-600" /> {feature}
                                    </li>
                                ))}
                            </ul>
                        </Card>
                    )}
                    {!service.cancel_requested_at && ['active', 'suspended', 'pending'].includes(service.status) && (
                        <Button variant="secondary" className="w-full" onClick={() => setCancelling(true)}>
                            {t('Request cancellation')}
                        </Button>
                    )}
                </div>
            </div>

            <Modal open={cancelling} onClose={() => setCancelling(false)} title={t('Request cancellation')}>
                <form onSubmit={cancel} className="space-y-4">
                    <p className="text-sm text-ink-500">
                        {recurring
                            ? t(
                                  "Your service stays active until the end of the current billing period. Tell us why you're leaving so we can improve.",
                              )
                            : t('Tell us why you want to cancel. Our team will review your request.')}
                    </p>
                    <Field label={t('Reason')} error={form.errors.reason}>
                        <Textarea
                            rows={4}
                            value={form.data.reason}
                            onChange={(e) => form.setData('reason', e.target.value)}
                        />
                    </Field>
                    <div className="flex justify-end gap-2">
                        <Button type="button" variant="ghost" onClick={() => setCancelling(false)}>
                            {t('Keep service')}
                        </Button>
                        <Button type="submit" variant="danger" disabled={form.processing}>
                            {t('Request cancellation')}
                        </Button>
                    </div>
                </form>
            </Modal>
        </ClientLayout>
    );
}

function ApplicationStatus({ application }: { application: NonNullable<HostingAccess['application']> }) {
    const t = useT();
    const message = {
        deploying: t(
            "We're building and deploying your application. This usually takes a few minutes; reload the page to check.",
        ),
        live: t('Your application is live.'),
        paused: t('Your application is paused, so visitors see a "back shortly" page.'),
        failed: t("Your application couldn't be set up. Please open a ticket so we can fix it."),
        unknown: t("The application's status can't be read right now."),
    }[application.state];

    return (
        <Card className="mb-6">
            <CardHeader title={t('Application')} />
            <div className="flex flex-wrap items-center justify-between gap-3 p-5">
                <p className="text-sm">{message}</p>
                {application.welcome && (
                    <a
                        href={application.welcome.url}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="inline-flex h-10 items-center rounded-xl bg-brand-600 px-4 text-sm font-semibold text-white hover:bg-brand-700"
                    >
                        {application.welcome.label}
                    </a>
                )}
            </div>
        </Card>
    );
}
