import { Head, Link } from '@inertiajs/react';

import SiteLayout from '@/layouts/SiteLayout';
import { formatDate } from '@/lib/format';
import { useT } from '@/lib/i18n';

export type Announcement = {
    id: number;
    slug: string;
    title: string;
    body: string;
    excerpt: string;
    published_at: string;
};

export default function Announcements({ announcements }: { announcements: Announcement[] }) {
    const t = useT();

    return (
        <SiteLayout>
            <Head title={t('Announcements')} />
            <div className="mx-auto max-w-3xl px-4 py-16 sm:px-6">
                <h1 className="text-4xl font-extrabold tracking-tight">{t('Announcements')}</h1>
                <div className="mt-10 divide-y divide-slate-100">
                    {announcements.length === 0 && <p className="text-ink-500">{t('No announcements yet.')}</p>}
                    {announcements.map((item) => (
                        <Link
                            key={item.id}
                            href={`/announcements/${item.slug}`}
                            className="block py-6 hover:opacity-80"
                        >
                            <p className="text-xs font-medium text-ink-500">{formatDate(item.published_at)}</p>
                            <p className="mt-1 text-lg font-bold">{item.title}</p>
                            <p className="mt-2 line-clamp-2 text-sm text-ink-500">{item.excerpt}</p>
                        </Link>
                    ))}
                </div>
            </div>
        </SiteLayout>
    );
}
