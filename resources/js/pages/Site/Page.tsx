import { Head } from '@inertiajs/react';

import BlockView from '@/components/blocks/BlockView';
import type { Block, BlockContext } from '@/components/blocks/definitions';
import SiteLayout from '@/layouts/SiteLayout';

type CmsPage = {
    id: number;
    slug: string;
    title: string;
    seo_title: string | null;
    meta_description: string | null;
    is_home: boolean;
    blocks: Block[];
};

export default function Page({ page, context }: { page: CmsPage; context: BlockContext }) {
    const title = page.seo_title || page.title;

    return (
        <SiteLayout>
            <Head title={title}>
                {page.meta_description && <meta name="description" content={page.meta_description} />}
                <meta property="og:title" content={title} />
                {page.meta_description && <meta property="og:description" content={page.meta_description} />}
            </Head>
            {page.blocks.length === 0 ? (
                <article className="mx-auto max-w-3xl px-4 py-16 sm:px-6">
                    <h1 className="text-4xl font-extrabold tracking-tight">{page.title}</h1>
                </article>
            ) : (
                page.blocks.map((block) => <BlockView key={block.id} block={block} context={context} />)
            )}
        </SiteLayout>
    );
}
