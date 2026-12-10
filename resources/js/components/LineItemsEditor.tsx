import { Button, Input, Textarea } from '@/components/ui';
import { toCents, useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';

export type DraftLine = { description: string; quantity: string; unit_amount: string };

export const emptyLine = (): DraftLine => ({ description: '', quantity: '1', unit_amount: '' });

export function toLineInput(lines: DraftLine[]) {
    return lines.map((line) => ({
        description: line.description,
        quantity: Number(line.quantity) || 1,
        unit_amount: toCents(line.unit_amount),
    }));
}

export function linesTotal(lines: DraftLine[]): number {
    return toLineInput(lines).reduce((sum, line) => sum + line.quantity * line.unit_amount, 0);
}

export default function LineItemsEditor({
    lines,
    onChange,
    error,
}: {
    lines: DraftLine[];
    onChange: (lines: DraftLine[]) => void;
    error?: string;
}) {
    const t = useT();
    const money = useMoney();
    const set = (index: number, patch: Partial<DraftLine>) =>
        onChange(lines.map((line, i) => (i === index ? { ...line, ...patch } : line)));

    return (
        <div>
            <div className="hidden grid-cols-[1fr_80px_120px_110px_32px] gap-3 px-1 pb-2 text-xs font-semibold tracking-wide text-ink-500 uppercase sm:grid">
                <span>{t('Description')}</span>
                <span>{t('Qty')}</span>
                <span>{t('Unit price')}</span>
                <span className="text-end">{t('Amount')}</span>
                <span />
            </div>
            <div className="space-y-3">
                {lines.map((line, index) => (
                    <div key={index} className="grid gap-3 sm:grid-cols-[1fr_80px_120px_110px_32px] sm:items-start">
                        <Textarea
                            rows={1}
                            placeholder={t('Description')}
                            value={line.description}
                            onChange={(e) => set(index, { description: e.target.value })}
                        />
                        <Input
                            inputMode="numeric"
                            value={line.quantity}
                            onChange={(e) => set(index, { quantity: e.target.value })}
                        />
                        <Input
                            inputMode="decimal"
                            placeholder="0.00"
                            value={line.unit_amount}
                            onChange={(e) => set(index, { unit_amount: e.target.value })}
                        />
                        <p className="pt-2 text-end text-sm font-medium">
                            {money((Number(line.quantity) || 1) * toCents(line.unit_amount))}
                        </p>
                        <button
                            type="button"
                            className="pt-2 text-ink-500 hover:text-rose-600 disabled:opacity-30"
                            disabled={lines.length === 1}
                            onClick={() => onChange(lines.filter((_, i) => i !== index))}
                            aria-label={t('Remove line')}
                        >
                            ✕
                        </button>
                    </div>
                ))}
            </div>
            {error && <p className="mt-2 text-sm font-medium text-rose-600">{t.message(error)}</p>}
            <div className="mt-4 flex items-center justify-between">
                <Button type="button" variant="secondary" size="sm" onClick={() => onChange([...lines, emptyLine()])}>
                    {t('Add line')}
                </Button>
                <p className="text-sm">
                    {t('Subtotal')} <span className="ms-2 text-lg font-bold">{money(linesTotal(lines))}</span>
                </p>
            </div>
        </div>
    );
}
