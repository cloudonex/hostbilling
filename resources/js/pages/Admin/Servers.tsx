import { Head, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import {
    Button,
    Card,
    CardHeader,
    Checkbox,
    Empty,
    Field,
    Input,
    Modal,
    PageHeader,
    Select,
    StatusBadge,
} from '@/components/ui';
import AdminLayout from '@/layouts/AdminLayout';
import { useT } from '@/lib/i18n';
import type { ModuleInfo } from '@/types';

type Server = {
    id: number;
    uuid: string;
    name: string;
    module: string;
    hostname: string;
    ip_address: string | null;
    username: string | null;
    port: number | null;
    secure: boolean;
    max_accounts: number | null;
    nameservers: string[];
    active: boolean;
};

export default function Servers({
    servers,
    counts,
    modules,
}: {
    servers: Server[];
    counts: Record<string, number>;
    modules: ModuleInfo[];
}) {
    const t = useT();
    const [editing, setEditing] = useState<Server | 'new' | null>(null);

    return (
        <AdminLayout>
            <Head title={t('Servers & modules')} />
            <PageHeader
                title={t('Servers & modules')}
                description={t('Connect hosting servers so services can be created automatically.')}
                actions={<Button onClick={() => setEditing('new')}>{t('Add server')}</Button>}
            />

            <Card className="mb-6">
                <CardHeader title={t('Provisioning modules')} />
                <div className="grid gap-3 p-5 sm:grid-cols-3">
                    {modules.map((module) => (
                        <div key={module.id} className="rounded-xl border border-slate-200 p-4">
                            <div className="flex items-center justify-between">
                                <p className="font-semibold">{module.name}</p>
                                <StatusBadge status={module.available ? 'available' : 'draft'} />
                            </div>
                            <p className="mt-1 text-xs text-ink-500 capitalize">
                                {module.kind === 'any' ? t('Any product') : t(':kind hosting', { kind: module.kind })}
                            </p>
                            {!module.available && <p className="mt-1 text-xs text-ink-500">{t('Coming soon')}</p>}
                        </div>
                    ))}
                </div>
            </Card>

            <Card>
                <CardHeader title={t('Servers')} />
                {servers.length === 0 ? (
                    <Empty
                        title={t('No servers yet')}
                        description={t(
                            "Manual products don't need a server. Add a cPanel/WHM server to automate shared hosting.",
                        )}
                    />
                ) : (
                    <div className="divide-y divide-slate-100">
                        {servers.map((server) => (
                            <div
                                key={server.id}
                                className="flex flex-wrap items-center justify-between gap-4 px-5 py-4"
                            >
                                <div>
                                    <p className="flex items-center gap-2 font-semibold">
                                        {server.name} <StatusBadge status={server.active ? 'active' : 'draft'} />
                                    </p>
                                    <p className="text-sm text-ink-500">
                                        {server.module} · {server.hostname}
                                        {server.ip_address ? ` · ${server.ip_address}` : ''} ·{' '}
                                        {t(':count accounts', {
                                            count: `${counts[server.id] ?? 0}${server.max_accounts ? ` / ${server.max_accounts}` : ''}`,
                                        })}
                                    </p>
                                </div>
                                <div className="flex gap-2">
                                    <Button
                                        variant="secondary"
                                        size="sm"
                                        onClick={() => router.post(`/admin/servers/${server.uuid}/test`)}
                                    >
                                        {t('Test connection')}
                                    </Button>
                                    <Button variant="ghost" size="sm" onClick={() => setEditing(server)}>
                                        {t('Edit')}
                                    </Button>
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        onClick={() =>
                                            confirm(t('Delete :name?', { name: server.name })) &&
                                            router.delete(`/admin/servers/${server.uuid}`)
                                        }
                                    >
                                        {t('Delete')}
                                    </Button>
                                </div>
                            </div>
                        ))}
                    </div>
                )}
            </Card>

            <Modal
                open={editing !== null}
                onClose={() => setEditing(null)}
                title={editing === 'new' ? t('Add server') : t('Edit server')}
                wide
            >
                {editing !== null && (
                    <ServerForm
                        server={editing === 'new' ? null : editing}
                        modules={modules}
                        onDone={() => setEditing(null)}
                    />
                )}
            </Modal>
        </AdminLayout>
    );
}

function ServerForm({ server, modules, onDone }: { server: Server | null; modules: ModuleInfo[]; onDone: () => void }) {
    const t = useT();
    const form = useForm({
        name: server?.name ?? '',
        module: server?.module ?? 'cpanel',
        hostname: server?.hostname ?? '',
        ip_address: server?.ip_address ?? '',
        username: server?.username ?? 'root',
        secret: '',
        port: server?.port ? String(server.port) : '',
        secure: server?.secure ?? true,
        max_accounts: server?.max_accounts ? String(server.max_accounts) : '',
        nameservers: [...(server?.nameservers ?? []), '', ''].slice(0, Math.max(2, server?.nameservers.length ?? 0)),
        active: server?.active ?? true,
    });

    const aeflow = form.data.module === 'aeflow';

    function chooseModule(module: string) {
        form.setData((data) => ({
            ...data,
            module,
            username: module === 'aeflow' && data.username === 'root' ? '' : data.username,
        }));
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            ip_address: data.ip_address || null,
            username: data.username || null,
            secret: data.secret || null,
            port: data.port ? Number(data.port) : null,
            max_accounts: data.max_accounts ? Number(data.max_accounts) : null,
        }));
        if (server) form.put(`/admin/servers/${server.uuid}`, { onSuccess: onDone });
        else form.post('/admin/servers', { onSuccess: onDone });
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <div className="grid gap-3 sm:grid-cols-2">
                <Field label={t('Name')} error={form.errors.name}>
                    <Input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} />
                </Field>
                <Field label={t('Module')}>
                    <Select value={form.data.module} onChange={(e) => chooseModule(e.target.value)}>
                        {modules
                            .filter((module) => module.id !== 'manual')
                            .map((module) => (
                                <option key={module.id} value={module.id} disabled={!module.available}>
                                    {module.name}
                                    {module.available ? '' : ` ${t('(coming soon)')}`}
                                </option>
                            ))}
                    </Select>
                </Field>
                <Field label={aeflow ? t('Aeflow address') : t('Hostname')} error={form.errors.hostname}>
                    <Input
                        placeholder={aeflow ? 'cloud.aeflow.com' : 'server1.example.com'}
                        value={form.data.hostname}
                        onChange={(e) => form.setData('hostname', e.target.value)}
                    />
                </Field>
                <Field
                    label={t('IP address')}
                    hint={aeflow ? t("The Aeflow server's IP, shown to clients for their DNS.") : undefined}
                >
                    <Input value={form.data.ip_address} onChange={(e) => form.setData('ip_address', e.target.value)} />
                </Field>
                <Field
                    label={aeflow ? t('Aeflow server ID') : t('Username')}
                    hint={aeflow ? t("In Aeflow, the ID in the server's address: /servers/<ID>.") : undefined}
                >
                    <Input value={form.data.username} onChange={(e) => form.setData('username', e.target.value)} />
                </Field>
                <Field
                    label={t('API token')}
                    hint={
                        server
                            ? t('Leave blank to keep the stored token. Stored encrypted.')
                            : aeflow
                              ? t('Aeflow: Settings, Agent access, a token that can make changes. Stored encrypted.')
                              : t('WHM: Manage API Tokens. Stored encrypted.')
                    }
                >
                    <Input
                        type="password"
                        autoComplete="off"
                        value={form.data.secret}
                        onChange={(e) => form.setData('secret', e.target.value)}
                    />
                </Field>
                <Field
                    label={t('Port')}
                    hint={aeflow ? t('Blank = the usual port') : t('Blank = module default (2087 for WHM)')}
                >
                    <Input
                        inputMode="numeric"
                        value={form.data.port}
                        onChange={(e) => form.setData('port', e.target.value)}
                    />
                </Field>
                <Field label={t('Max accounts')}>
                    <Input
                        inputMode="numeric"
                        value={form.data.max_accounts}
                        onChange={(e) => form.setData('max_accounts', e.target.value)}
                    />
                </Field>
                {form.data.nameservers.map((ns, index) => (
                    <Field key={index} label={t('Nameserver :number', { number: index + 1 })}>
                        <Input
                            value={ns}
                            onChange={(e) =>
                                form.setData(
                                    'nameservers',
                                    form.data.nameservers.map((value, i) => (i === index ? e.target.value : value)),
                                )
                            }
                        />
                    </Field>
                ))}
            </div>
            <div className="flex gap-6">
                <Checkbox
                    label={t('Use HTTPS')}
                    checked={form.data.secure}
                    onChange={(value) => form.setData('secure', value)}
                />
                <Checkbox
                    label={t('Active')}
                    checked={form.data.active}
                    onChange={(value) => form.setData('active', value)}
                />
            </div>
            <Button type="submit" className="w-full" disabled={form.processing}>
                {t('Save server')}
            </Button>
        </form>
    );
}
