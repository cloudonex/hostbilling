import { Head, Link } from '@inertiajs/react';

import PlanGrid from '@/components/PlanGrid';
import RichText from '@/components/RichText';
import { cx } from '@/components/ui';
import SiteLayout from '@/layouts/SiteLayout';
import { useT } from '@/lib/i18n';
import { groupUrl, type Group as GroupType, type ProductCard } from '@/types';

export default function Group({
    group,
    groups,
    products,
    description,
}: {
    group: GroupType;
    groups: GroupType[];
    products: ProductCard[];
    /** Safe HTML from the group's markdown description. */
    description: string | null;
}) {
    const t = useT();

    return (
        <SiteLayout>
            <Head title={group.name} />
            <section className="bg-linear-to-b from-brand-50 to-white">
                <div className="mx-auto max-w-7xl px-4 pt-16 pb-10 text-center sm:px-6">
                    <div className="mb-8 inline-flex flex-wrap justify-center gap-2">
                        {groups.map((item) => (
                            <Link
                                key={item.id}
                                href={groupUrl(item)}
                                className={cx(
                                    'rounded-full px-4 py-1.5 text-sm font-semibold',
                                    item.id === group.id
                                        ? 'bg-brand-600 text-white'
                                        : 'bg-white text-ink-700 ring-1 ring-slate-200 hover:ring-brand-300',
                                )}
                            >
                                {item.name}
                            </Link>
                        ))}
                    </div>
                    <h1 className="text-4xl font-extrabold tracking-tight sm:text-5xl">{group.name}</h1>
                    {group.headline && <p className="mx-auto mt-4 max-w-2xl text-lg text-ink-500">{group.headline}</p>}
                    {description && <RichText html={description} className="mx-auto mt-6 max-w-2xl text-start" />}
                </div>
            </section>
            <section className="mx-auto max-w-7xl px-4 pb-24 sm:px-6">
                <PlanGrid products={products} />
                <p className="mt-10 text-center text-sm text-ink-500">
                    {t('Prices exclude applicable taxes.')}
                    {group.storefront === 'hosting' && ` ${t('30-day money-back guarantee on hosting plans.')}`}
                </p>
            </section>
        </SiteLayout>
    );
}
