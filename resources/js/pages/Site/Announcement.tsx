import { Head, Link } from '@inertiajs/react';

import SiteLayout from '@/layouts/SiteLayout';
import { formatDate } from '@/lib/format';
import { useT } from '@/lib/i18n';
import type { Announcement as Item } from '@/pages/Site/Announcements';

export default function Announcement({ announcement }: { announcement: Item }) {
    const t = useT();

    return (
        <SiteLayout>
            <Head title={announcement.title} />
            <article className="mx-auto max-w-3xl px-4 py-16 sm:px-6">
                <Link href="/announcements" className="text-sm font-semibold text-brand-600">
                    <span className="inline-block rtl:-scale-x-100">←</span> {t('All announcements')}
                </Link>
                <p className="mt-6 text-sm text-ink-500">{formatDate(announcement.published_at)}</p>
                <h1 className="mt-1 text-4xl font-extrabold tracking-tight">{announcement.title}</h1>
                <div className="mt-8">
                    <div className="rich-text" dangerouslySetInnerHTML={{ __html: announcement.body }} />
                </div>
            </article>
        </SiteLayout>
    );
}
