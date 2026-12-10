import { useState } from 'react';

import { Checkbox, Field, Input, Select, Textarea, cx } from '@/components/ui';
import MediaPicker from '@/components/MediaPicker';
import { useT } from '@/lib/i18n';

import { type BlockContext, type BlockData, type FieldDef, str } from './definitions';

/** The settings form for a block, built from its field definitions. */
export default function BlockFields({
    fields,
    data,
    onChange,
    context,
}: {
    fields: FieldDef[];
    data: BlockData;
    onChange: (data: BlockData) => void;
    context: BlockContext;
}) {
    const t = useT();
    const set = (key: string, value: unknown) => onChange({ ...data, [key]: value });

    return (
        <div className="space-y-4">
            {fields.map((field) => {
                const value = data[field.key];
                switch (field.kind) {
                    case 'text':
                    case 'url':
                        return (
                            <Field key={field.key} label={t(field.label)} hint={field.hint ? t(field.hint) : undefined}>
                                <Input
                                    value={str(value)}
                                    placeholder={field.placeholder}
                                    onChange={(event) => set(field.key, event.target.value)}
                                    inputMode={field.kind === 'url' ? 'url' : undefined}
                                />
                            </Field>
                        );
                    case 'textarea':
                        return (
                            <Field key={field.key} label={t(field.label)} hint={field.hint ? t(field.hint) : undefined}>
                                <Textarea
                                    rows={3}
                                    value={str(value)}
                                    onChange={(event) => set(field.key, event.target.value)}
                                />
                            </Field>
                        );
                    case 'image':
                        return (
                            <ImageField
                                key={field.key}
                                label={t(field.label)}
                                hint={field.hint ? t(field.hint) : undefined}
                                value={str(value)}
                                onChange={(url) => set(field.key, url)}
                            />
                        );
                    case 'select': {
                        const options =
                            field.options === 'groups'
                                ? (context?.groups ?? []).map((group) => ({ value: group.slug, label: group.name }))
                                : field.options.map((option) => ({ ...option, label: t(option.label) }));
                        return (
                            <Field key={field.key} label={t(field.label)}>
                                <Select value={str(value)} onChange={(event) => set(field.key, event.target.value)}>
                                    {field.options === 'groups' && <option value="">{t('First group')}</option>}
                                    {options.map((option) => (
                                        <option key={option.value} value={option.value}>
                                            {option.label}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                        );
                    }
                    case 'toggle':
                        return (
                            <Checkbox
                                key={field.key}
                                label={t(field.label)}
                                description={field.hint ? t(field.hint) : undefined}
                                checked={value === true}
                                onChange={(checked) => set(field.key, checked)}
                            />
                        );
                    case 'number':
                        return (
                            <Field key={field.key} label={t(field.label)}>
                                <Input
                                    type="number"
                                    min={field.min}
                                    max={field.max}
                                    value={Number(value) || field.min}
                                    onChange={(event) =>
                                        set(
                                            field.key,
                                            Math.min(
                                                field.max,
                                                Math.max(field.min, Number(event.target.value) || field.min),
                                            ),
                                        )
                                    }
                                />
                            </Field>
                        );
                    case 'items': {
                        const items = (Array.isArray(value) ? value : []) as BlockData[];
                        const update = (next: BlockData[]) => set(field.key, next);
                        return (
                            <div key={field.key}>
                                <p className="mb-2 text-sm font-medium text-ink-700">{t(field.label)}</p>
                                <div className="space-y-2">
                                    {items.map((item, index) => (
                                        <Repeated
                                            key={index}
                                            title={
                                                str(item[field.fields[0].key]) ||
                                                t(':item :number', { item: t(field.item), number: index + 1 })
                                            }
                                            onRemove={() => update(items.filter((_, i) => i !== index))}
                                            onMove={(direction) => {
                                                const target = index + direction;
                                                if (target < 0 || target >= items.length) return;
                                                const next = [...items];
                                                [next[index], next[target]] = [next[target], next[index]];
                                                update(next);
                                            }}
                                        >
                                            <BlockFields
                                                fields={field.fields}
                                                data={item}
                                                context={context}
                                                onChange={(changed) =>
                                                    update(
                                                        items.map((existing, i) => (i === index ? changed : existing)),
                                                    )
                                                }
                                            />
                                        </Repeated>
                                    ))}
                                </div>
                                <button
                                    type="button"
                                    onClick={() => update([...items, structuredClone(field.blank)])}
                                    className="mt-2 w-full rounded-lg border border-dashed border-slate-300 py-2 text-sm font-medium text-ink-500 hover:border-brand-400 hover:text-brand-700"
                                >
                                    {t('+ Add :item', { item: t(field.item) })}
                                </button>
                            </div>
                        );
                    }
                }
            })}
        </div>
    );
}

function Repeated({
    title,
    onRemove,
    onMove,
    children,
}: {
    title: string;
    onRemove: () => void;
    onMove: (direction: -1 | 1) => void;
    children: React.ReactNode;
}) {
    const t = useT();
    const [open, setOpen] = useState(false);

    return (
        <div className="rounded-lg border border-slate-200 bg-slate-50/60">
            <div className="flex items-center gap-1 px-2 py-1.5">
                <button
                    type="button"
                    onClick={() => setOpen(!open)}
                    className="flex-1 truncate px-1 text-start text-sm font-medium"
                    aria-expanded={open}
                >
                    <span className={cx('me-1.5 inline-block text-ink-500 transition', open && 'rotate-90')}>›</span>
                    {title}
                </button>
                <MiniButton label={t('Move up')} onClick={() => onMove(-1)}>
                    ↑
                </MiniButton>
                <MiniButton label={t('Move down')} onClick={() => onMove(1)}>
                    ↓
                </MiniButton>
                <MiniButton label={t('Remove')} onClick={onRemove}>
                    ✕
                </MiniButton>
            </div>
            {open && <div className="border-t border-slate-200 bg-white p-3">{children}</div>}
        </div>
    );
}

function MiniButton({ label, onClick, children }: { label: string; onClick: () => void; children: React.ReactNode }) {
    return (
        <button
            type="button"
            title={label}
            aria-label={label}
            onClick={onClick}
            className="grid size-7 place-items-center rounded text-xs text-ink-500 hover:bg-slate-200"
        >
            {children}
        </button>
    );
}

export function ImageField({
    label,
    hint,
    value,
    onChange,
}: {
    label: string;
    hint?: string;
    value: string;
    onChange: (url: string) => void;
}) {
    const t = useT();
    const [picking, setPicking] = useState(false);

    return (
        <div>
            <p className="mb-1.5 text-sm font-medium text-ink-700">{label}</p>
            <div className="flex items-center gap-3">
                <div className="grid size-16 shrink-0 place-items-center overflow-hidden rounded-lg border border-slate-200 bg-slate-50">
                    {value ? (
                        <img src={value} alt="" className="size-full object-cover" />
                    ) : (
                        <span className="text-[10px] text-ink-500">{t('None')}</span>
                    )}
                </div>
                <div className="flex flex-col items-start gap-1">
                    <button
                        type="button"
                        onClick={() => setPicking(true)}
                        className="text-sm font-semibold text-brand-600 hover:text-brand-700"
                    >
                        {value ? t('Replace image') : t('Choose image')}
                    </button>
                    {value && (
                        <button
                            type="button"
                            onClick={() => onChange('')}
                            className="text-xs text-ink-500 hover:text-rose-600"
                        >
                            {t('Remove')}
                        </button>
                    )}
                </div>
            </div>
            {hint && <p className="mt-1 text-xs text-ink-500">{hint}</p>}
            <MediaPicker open={picking} onClose={() => setPicking(false)} onSelect={(media) => onChange(media.url)} />
        </div>
    );
}
