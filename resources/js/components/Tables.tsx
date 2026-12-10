import { Link } from '@inertiajs/react';

import { Empty, StatusBadge, Table, Td, Th } from '@/components/ui';
import { cycleAdjective, formatDate, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { DomainRow, InvoiceRow, ServiceRow } from '@/types';

export function ServicesTable({ services, base }: { services: ServiceRow[]; base: string }) {
    const t = useT();
    const money = useMoney();
    if (services.length === 0)
        return <Empty title={t('No services yet')} description={t('Hosting plans you order will appear here.')} />;

    return (
        <Table>
            <thead>
                <tr>
                    <Th>{t('Service')}</Th>
                    <Th>{t('Price')}</Th>
                    <Th>{t('Next due')}</Th>
                    <Th>{t('Status')}</Th>
                </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
                {services.map((service) => (
                    <tr key={service.id} className="hover:bg-slate-50">
                        <Td>
                            <Link
                                href={`${base}/services/${service.uuid}`}
                                className="font-semibold text-ink-900 hover:text-brand-700"
                            >
                                {service.product}
                            </Link>
                            <p className="text-xs text-ink-500">{service.domain ?? `#${service.id}`}</p>
                        </Td>
                        <Td>
                            {money(service.recurring_amount)}
                            <p className="text-xs text-ink-500">{cycleAdjective(service.billing_cycle)}</p>
                        </Td>
                        <Td>{formatDate(service.next_due_date)}</Td>
                        <Td>
                            <StatusBadge status={service.status} />
                        </Td>
                    </tr>
                ))}
            </tbody>
        </Table>
    );
}

export function InvoicesTable({ invoices, base }: { invoices: InvoiceRow[]; base: string }) {
    const t = useT();
    const money = useMoney();
    if (invoices.length === 0) return <Empty title={t('No invoices')} />;

    return (
        <Table>
            <thead>
                <tr>
                    <Th>{t('Invoice')}</Th>
                    <Th>{t('Issued')}</Th>
                    <Th>{t('Due')}</Th>
                    <Th>{t('Total')}</Th>
                    <Th>{t('Status')}</Th>
                </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
                {invoices.map((invoice) => (
                    <tr key={invoice.id} className="hover:bg-slate-50">
                        <Td>
                            <Link
                                href={`${base}/invoices/${invoice.uuid}`}
                                className="font-semibold text-ink-900 hover:text-brand-700"
                            >
                                {invoice.number}
                            </Link>
                        </Td>
                        <Td>{formatDate(invoice.issue_date)}</Td>
                        <Td>{formatDate(invoice.due_date)}</Td>
                        <Td className="font-medium">{money(invoice.total)}</Td>
                        <Td>
                            <StatusBadge status={invoice.status} />
                        </Td>
                    </tr>
                ))}
            </tbody>
        </Table>
    );
}

export function DomainsTable({ domains, base }: { domains: DomainRow[]; base: string }) {
    const t = useT();
    const money = useMoney();
    if (domains.length === 0)
        return (
            <Empty title={t('No domains yet')} description={t('Register or transfer a domain to manage it here.')} />
        );

    return (
        <Table>
            <thead>
                <tr>
                    <Th>{t('Domain')}</Th>
                    <Th>{t('Expires')}</Th>
                    <Th>{t('Next due')}</Th>
                    <Th>{t('Price')}</Th>
                    <Th>{t('Status')}</Th>
                </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
                {domains.map((domain) => (
                    <tr key={domain.id} className="hover:bg-slate-50">
                        <Td>
                            <Link
                                href={`${base}/domains/${domain.uuid}`}
                                className="font-semibold text-ink-900 hover:text-brand-700"
                            >
                                {domain.name}
                            </Link>
                            <p className="text-xs text-ink-500 capitalize">
                                {domain.kind === 'transfer'
                                    ? t('transfer')
                                    : domain.kind === 'register'
                                      ? t('register')
                                      : domain.kind}
                                {domain.auto_renew ? ` · ${t('auto-renew')}` : ''}
                            </p>
                        </Td>
                        <Td>{formatDate(domain.expiry_date)}</Td>
                        <Td>{formatDate(domain.next_due_date)}</Td>
                        <Td>
                            {money(domain.recurring_amount)}
                            <p className="text-xs text-ink-500">{cycleAdjective(domain.billing_cycle)}</p>
                        </Td>
                        <Td>
                            <StatusBadge status={domain.status} />
                        </Td>
                    </tr>
                ))}
            </tbody>
        </Table>
    );
}
