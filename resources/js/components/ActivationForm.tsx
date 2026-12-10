import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Checkbox, Field, Input, Select, Textarea } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { ServerOption } from '@/types';

export default function ActivationForm({
    serviceKey,
    servers,
    serverId,
    hosting = true,
    onDone,
}: {
    serviceKey: string;
    servers: ServerOption[];
    serverId: number | null;
    hosting?: boolean;
    onDone?: () => void;
}) {
    const t = useT();
    const form = useForm({
        server_id: serverId ? String(serverId) : '',
        username: '',
        password: '',
        dedicated_ip: '',
        access_details: '',
        license_key: '',
        send_email: true,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            server_id: data.server_id ? Number(data.server_id) : null,
            username: data.username || null,
            password: data.password || null,
            dedicated_ip: data.dedicated_ip || null,
            access_details: data.access_details || null,
            license_key: data.license_key || null,
        }));
        form.post(`/admin/services/${serviceKey}/activation`, { preserveScroll: true, onSuccess: onDone });
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <p className="text-sm text-ink-500">
                {hosting
                    ? t('Set the account up on your server, then record the login details here.')
                    : t(
                          'Record what the customer needs: a licence key, links, or notes about the delivered work.',
                      )}{' '}
                {t('The client sees them in their portal and, if you choose, gets a welcome email.')}
            </p>
            {!hosting && (
                <Field
                    label={t('Licence keys')}
                    hint={t('One per line. Stored encrypted.')}
                    error={form.errors.license_key}
                >
                    <Textarea
                        rows={3}
                        className="font-mono text-xs"
                        value={form.data.license_key}
                        onChange={(e) => form.setData('license_key', e.target.value)}
                    />
                </Field>
            )}
            <div className={hosting ? 'grid gap-4 sm:grid-cols-2' : 'hidden'}>
                <Field label={t('Server')}>
                    <Select value={form.data.server_id} onChange={(e) => form.setData('server_id', e.target.value)}>
                        <option value="">{t('None')}</option>
                        {servers.map((server) => (
                            <option key={server.id} value={server.id}>
                                {server.name} ({server.hostname})
                            </option>
                        ))}
                    </Select>
                </Field>
                <Field label={t('Dedicated IP')}>
                    <Input
                        value={form.data.dedicated_ip}
                        onChange={(e) => form.setData('dedicated_ip', e.target.value)}
                    />
                </Field>
                <Field label={t('Username')}>
                    <Input value={form.data.username} onChange={(e) => form.setData('username', e.target.value)} />
                </Field>
                <Field label={t('Password')}>
                    <Input value={form.data.password} onChange={(e) => form.setData('password', e.target.value)} />
                </Field>
            </div>
            <Field
                label={hosting ? t('Access details') : t('Delivery details')}
                hint={
                    hosting
                        ? t('Control panel URL, SSH port, root details, nameservers — anything the client needs.')
                        : t('Links, login details, or a summary of the delivered work.')
                }
            >
                <Textarea
                    rows={5}
                    value={form.data.access_details}
                    onChange={(e) => form.setData('access_details', e.target.value)}
                />
            </Field>
            <Checkbox
                label={t('Email the welcome message with these details')}
                checked={form.data.send_email}
                onChange={(value) => form.setData('send_email', value)}
            />
            <Button type="submit" disabled={form.processing}>
                {t('Activate service')}
            </Button>
        </form>
    );
}
