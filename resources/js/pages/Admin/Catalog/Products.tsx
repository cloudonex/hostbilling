import { Head, Link, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import {
    Button,
    ButtonLink,
    Card,
    CardHeader,
    Checkbox,
    Field,
    Input,
    Modal,
    PageHeader,
    Select,
    StatusBadge,
    Table,
    Td,
    Th,
} from '@/components/ui';
import MarkdownEditor from '@/components/MarkdownEditor';
import TranslationsCard, {
    type ContentLanguage,
    draftsFrom,
    draftsToPayload,
    type TranslationField,
} from '@/components/TranslationsCard';
import AdminLayout from '@/layouts/AdminLayout';
import { useMoney } from '@/lib/format';
import { useT } from '@/lib/i18n';
import { groupUrl, type Group } from '@/types';

type Row = {
    id: number;
    uuid: string;
    group_id: number;
    group_name: string;
    kind: string;
    name: string;
    slug: string;
    module: string;
    hidden: boolean;
    sort: number;
    active_services: number;
    from_price: number | null;
    one_time: boolean | null;
};

export default function Products({
    groups,
    products,
    content_languages,
}: {
    groups: Group[];
    products: Row[];
    content_languages: ContentLanguage[];
}) {
    const t = useT();
    const money = useMoney();
    const [editing, setEditing] = useState<Group | 'new' | null>(null);

    return (
        <AdminLayout>
            <Head title={t('Products')} />
            <PageHeader
                title={t('Products')}
                description={t('Plans grouped into store categories.')}
                actions={
                    <>
                        <Button variant="secondary" onClick={() => setEditing('new')}>
                            {t('New group')}
                        </Button>
                        <ButtonLink href="/admin/products/create">{t('New product')}</ButtonLink>
                    </>
                }
            />
            <div className="space-y-6">
                {groups.map((group) => {
                    const items = products.filter((product) => product.group_id === group.id);
                    return (
                        <Card key={group.id}>
                            <CardHeader
                                title={
                                    <span className="flex items-center gap-2">
                                        {group.name} {group.hidden && <StatusBadge status="hidden" />}
                                    </span>
                                }
                                description={groupUrl(group)}
                                actions={
                                    <>
                                        <Button variant="ghost" size="sm" onClick={() => setEditing(group)}>
                                            {t('Edit group')}
                                        </Button>
                                        {items.length === 0 && (
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                onClick={() =>
                                                    confirm(t('Delete this group?')) &&
                                                    router.delete(`/admin/groups/${group.uuid}`)
                                                }
                                            >
                                                {t('Delete')}
                                            </Button>
                                        )}
                                    </>
                                }
                            />
                            {items.length === 0 ? (
                                <p className="px-5 py-6 text-sm text-ink-500">{t('No products in this group.')}</p>
                            ) : (
                                <Table>
                                    <thead>
                                        <tr>
                                            <Th>{t('Product')}</Th>
                                            <Th>{t('Type')}</Th>
                                            <Th>{t('Provisioning')}</Th>
                                            <Th>{t('From')}</Th>
                                            <Th>{t('Active')}</Th>
                                            <Th />
                                        </tr>
                                    </thead>
                                    <tbody className="divide-y divide-slate-100">
                                        {items.map((product) => (
                                            <tr key={product.id} className="hover:bg-slate-50">
                                                <Td>
                                                    <Link
                                                        href={`/admin/products/${product.uuid}/edit`}
                                                        className="font-semibold hover:text-brand-700"
                                                    >
                                                        {product.name}
                                                    </Link>
                                                    {product.hidden && <StatusBadge status="hidden" className="ms-2" />}
                                                </Td>
                                                <Td className="capitalize">{product.kind}</Td>
                                                <Td className="capitalize">{product.module}</Td>
                                                <Td>
                                                    {product.from_price === null
                                                        ? '—'
                                                        : product.one_time
                                                          ? t(':price once', { price: money(product.from_price) })
                                                          : t(':price/mo', { price: money(product.from_price) })}
                                                </Td>
                                                <Td>{product.active_services}</Td>
                                                <Td className="text-end">
                                                    <Button
                                                        variant="ghost"
                                                        size="sm"
                                                        onClick={() =>
                                                            confirm(t('Delete :name?', { name: product.name })) &&
                                                            router.delete(`/admin/products/${product.uuid}`)
                                                        }
                                                    >
                                                        {t('Delete')}
                                                    </Button>
                                                </Td>
                                            </tr>
                                        ))}
                                    </tbody>
                                </Table>
                            )}
                        </Card>
                    );
                })}
            </div>
            <Modal
                open={editing !== null}
                onClose={() => setEditing(null)}
                title={editing === 'new' ? t('New group') : t('Edit group')}
            >
                {editing !== null && (
                    <GroupForm
                        group={editing === 'new' ? null : editing}
                        languages={content_languages}
                        onDone={() => setEditing(null)}
                    />
                )}
            </Modal>
        </AdminLayout>
    );
}

function GroupForm({
    group,
    languages,
    onDone,
}: {
    group: Group | null;
    languages: ContentLanguage[];
    onDone: () => void;
}) {
    const t = useT();
    const fields: TranslationField[] = [
        { key: 'name', label: t('Name'), original: group?.name },
        { key: 'headline', label: t('Headline'), original: group?.headline },
        { key: 'description', label: t('Description'), kind: 'markdown', compact: true },
    ];
    const form = useForm({
        translations: draftsFrom(group?.translations, fields),
        name: group?.name ?? '',
        slug: group?.slug ?? '',
        headline: group?.headline ?? '',
        description: group?.description ?? '',
        sort: String(group?.sort ?? 0),
        hidden: group?.hidden ?? false,
        storefront: group?.storefront ?? 'hosting',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            slug: data.slug || data.name,
            sort: Number(data.sort) || 0,
            headline: data.headline || null,
            description: data.description || null,
            translations: draftsToPayload(data.translations, fields),
        }));
        if (group) form.put(`/admin/groups/${group.uuid}`, { onSuccess: onDone });
        else form.post('/admin/groups', { onSuccess: onDone });
    }

    return (
        <form onSubmit={submit} className="space-y-4">
            <Field label={t('Name')} error={form.errors.name}>
                <Input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} />
            </Field>
            <Field
                label={t('Storefront')}
                error={form.errors.storefront}
                hint={t('Hosting groups live under /hosting; services, apps and licences under /store.')}
            >
                <Select
                    value={form.data.storefront}
                    onChange={(e) => form.setData('storefront', e.target.value as 'hosting' | 'store')}
                >
                    <option value="hosting">{t('Hosting')}</option>
                    <option value="store">{t('Services & apps')}</option>
                </Select>
            </Field>
            <Field
                label={t('Slug')}
                error={form.errors.slug}
                hint={t('Used in the URL: :url', { url: `/${form.data.storefront}/${form.data.slug || 'slug'}` })}
            >
                <Input value={form.data.slug} onChange={(e) => form.setData('slug', e.target.value)} />
            </Field>
            <Field label={t('Headline')}>
                <Input value={form.data.headline} onChange={(e) => form.setData('headline', e.target.value)} />
            </Field>
            <Field group label={t('Description')} hint={t('Shown under the headline on the group page.')}>
                <MarkdownEditor
                    compact
                    value={form.data.description}
                    onChange={(value) => form.setData('description', value)}
                />
            </Field>
            <Field label={t('Sort order')}>
                <Input
                    inputMode="numeric"
                    value={form.data.sort}
                    onChange={(e) => form.setData('sort', e.target.value)}
                />
            </Field>
            {languages.length > 0 && (
                <details className="rounded-xl border border-slate-200 p-4">
                    <summary className="cursor-pointer text-sm font-semibold text-ink-700">{t('Translations')}</summary>
                    <div className="mt-4">
                        <TranslationsCard
                            flat
                            languages={languages}
                            value={form.data.translations}
                            onChange={(translations) => form.setData('translations', translations)}
                            fields={fields}
                        />
                    </div>
                </details>
            )}
            <Checkbox
                label={t('Hide from the store')}
                checked={form.data.hidden}
                onChange={(value) => form.setData('hidden', value)}
            />
            <Button type="submit" className="w-full" disabled={form.processing}>
                {t('Save group')}
            </Button>
        </form>
    );
}
