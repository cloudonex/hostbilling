import { cx } from '@/components/ui';
import { useT } from '@/lib/i18n';

/** A tax on an invoice, quote or cart; `rate` is in thousandths of a percent. */
export type TaxLine = { name: string; rate: number; amount: number };

export function formatRate(rate: number): string {
    return `${Number((rate / 1000).toFixed(3))}%`;
}

/**
 * One row per tax. With prices that include tax, the rows say how much of the total is tax instead of adding to it.
 */
export default function TaxRows({
    taxes,
    inclusive,
    money,
    className,
}: {
    taxes: TaxLine[];
    inclusive: boolean;
    money: (cents: number) => string;
    className?: string;
}) {
    const t = useT();

    return (
        <>
            {taxes.map((tax) => (
                <div key={`${tax.name}-${tax.rate}`} className={cx('flex justify-between gap-4', className)}>
                    <span className="text-ink-500">
                        {inclusive
                            ? t('Includes :tax (:rate)', { tax: tax.name, rate: formatRate(tax.rate) })
                            : `${tax.name} (${formatRate(tax.rate)})`}
                    </span>
                    <span>{money(tax.amount)}</span>
                </div>
            ))}
        </>
    );
}
