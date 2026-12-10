import { usePage } from '@inertiajs/react';
import { useMemo } from 'react';

import { Input, Select } from '@/components/ui';
import { useT } from '@/lib/i18n';
import { countries, STATES } from '@/lib/regions';
import type { SharedProps } from '@/types';

/** A country picker that stores ISO codes, named in the visitor's language. */
export function CountrySelect({
    value,
    onChange,
    placeholder,
    className,
}: {
    value: string;
    onChange: (code: string) => void;
    /** The empty choice's label; defaults to "Choose a country". */
    placeholder?: string;
    className?: string;
}) {
    const t = useT();
    const { locale } = usePage<SharedProps>().props;
    const options = useMemo(() => countries(locale.current), [locale.current]);
    const known = !value || options.some(([code]) => code === value);

    return (
        <Select value={value} onChange={(event) => onChange(event.target.value)} className={className}>
            <option value="">{placeholder ?? t('Choose a country')}</option>
            {!known && <option value={value}>{value}</option>}
            {options.map(([code, name]) => (
                <option key={code} value={code}>
                    {name}
                </option>
            ))}
        </Select>
    );
}

/**
 * A state or province: a list for countries where tax depends on it (Canada, India, the US, Australia), free text
 * elsewhere.
 */
export function StateInput({
    country,
    value,
    onChange,
    className,
}: {
    country: string;
    value: string;
    onChange: (value: string) => void;
    className?: string;
}) {
    const t = useT();
    const states = STATES[country];

    if (!states) {
        return <Input value={value} onChange={(event) => onChange(event.target.value)} className={className} />;
    }

    const known = !value || states.some(([code]) => code === value);
    return (
        <Select value={value} onChange={(event) => onChange(event.target.value)} className={className}>
            <option value="">{t('Choose…')}</option>
            {!known && <option value={value}>{value}</option>}
            {states.map(([code, name]) => (
                <option key={code} value={code}>
                    {name}
                </option>
            ))}
        </Select>
    );
}
