import { Select } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { ClientOption } from '@/types';

export default function ClientSelect({
    clients,
    value,
    onChange,
    allowEmpty,
}: {
    clients: ClientOption[];
    value: string;
    onChange: (value: string) => void;
    allowEmpty?: string;
}) {
    const t = useT();

    return (
        <Select value={value} onChange={(e) => onChange(e.target.value)}>
            <option value="">{allowEmpty ?? t('Choose a client…')}</option>
            {clients.map((client) => (
                <option key={client.id} value={client.id}>
                    {client.name} — {client.email}
                </option>
            ))}
        </Select>
    );
}
