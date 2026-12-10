import { tk } from '@/lib/i18n';
import type { Group, ProductCard, Tld } from '@/types';

export type BlockData = Record<string, unknown>;
export type Block = { id: string; type: BlockType; data: BlockData };

export type BlockContext = {
    groups: Group[];
    products: ProductCard[];
    tlds: Tld[];
    announcements: { id: number; slug: string; title: string; excerpt: string; published_at: string }[];
} | null;

export type Option = { value: string; label: string };

export type FieldDef =
    | { key: string; label: string; kind: 'text' | 'url' | 'textarea' | 'image'; hint?: string; placeholder?: string }
    | { key: string; label: string; kind: 'select'; options: Option[] | 'groups' }
    | { key: string; label: string; kind: 'toggle'; hint?: string }
    | { key: string; label: string; kind: 'number'; min: number; max: number }
    | { key: string; label: string; kind: 'items'; item: string; fields: FieldDef[]; blank: BlockData };

export type BlockType =
    | 'hero'
    | 'rich_text'
    | 'plans'
    | 'groups'
    | 'features'
    | 'domain_search'
    | 'cta'
    | 'faq'
    | 'image'
    | 'image_text'
    | 'testimonials'
    | 'announcements'
    | 'spacer';

export type BlockDef = {
    type: BlockType;
    label: string;
    description: string;
    category: 'Layout' | 'Content' | 'Store' | 'Marketing';
    defaults: BlockData;
    fields: FieldDef[];
};

const tone = (...values: [string, string][]): Option[] => values.map(([value, label]) => ({ value, label }));

const BUTTON = (prefix: string, textLabel: string, linkLabel: string): FieldDef[] => [
    { key: `${prefix}_label`, label: textLabel, kind: 'text' },
    { key: `${prefix}_url`, label: linkLabel, kind: 'url', placeholder: '/hosting/shared-hosting' },
];

export const BLOCKS: BlockDef[] = [
    {
        type: 'hero',
        label: tk('Hero'),
        description: tk('Big headline with buttons, an optional domain search and starting price.'),
        category: 'Layout',
        defaults: {
            eyebrow: '',
            heading: 'Your headline goes here',
            text: 'A short sentence that explains what you offer and why it matters.',
            primary_label: 'Get started',
            primary_url: '/hosting/shared-hosting',
            secondary_label: '',
            secondary_url: '',
            style: 'dark',
            domain_search: false,
            show_price: true,
            image: '',
        },
        fields: [
            { key: 'eyebrow', label: tk('Badge'), kind: 'text', hint: tk('Small label above the headline.') },
            { key: 'heading', label: tk('Headline'), kind: 'textarea' },
            { key: 'text', label: tk('Text'), kind: 'textarea' },
            ...BUTTON('primary', tk('Main button text'), tk('Main button link')),
            ...BUTTON('secondary', tk('Second button text'), tk('Second button link')),
            {
                key: 'style',
                label: tk('Background'),
                kind: 'select',
                options: tone(['dark', tk('Dark')], ['brand', tk('Brand colour')], ['light', tk('Light')]),
            },
            { key: 'domain_search', label: tk('Show domain search'), kind: 'toggle' },
            { key: 'show_price', label: tk('Show lowest plan price'), kind: 'toggle' },
            { key: 'image', label: tk('Side image'), kind: 'image', hint: tk('Shown when the domain search is off.') },
        ],
    },
    {
        type: 'rich_text',
        label: tk('Text'),
        description: tk('Formatted text: headings, lists, links, quotes, tables, code and images.'),
        category: 'Content',
        // Written in markdown; the server adds the `html` it shows when the page is saved.
        defaults: { markdown: '## New section\n\nStart writing…', width: 'narrow' },
        fields: [
            {
                key: 'width',
                label: tk('Width'),
                kind: 'select',
                options: tone(['narrow', tk('Readable')], ['wide', tk('Wide')]),
            },
        ],
    },
    {
        type: 'image_text',
        label: tk('Image + text'),
        description: tk('An image beside a heading, text and a button.'),
        category: 'Content',
        defaults: {
            heading: 'Tell your story',
            text: 'Describe a feature, a service or your team.',
            image: '',
            image_side: 'right',
            button_label: '',
            button_url: '',
        },
        fields: [
            { key: 'heading', label: tk('Heading'), kind: 'text' },
            { key: 'text', label: tk('Text'), kind: 'textarea' },
            { key: 'image', label: tk('Image'), kind: 'image' },
            {
                key: 'image_side',
                label: tk('Image side'),
                kind: 'select',
                options: tone(['right', tk('Right')], ['left', tk('Left')]),
            },
            ...BUTTON('button', tk('Button text'), tk('Button link')),
        ],
    },
    {
        type: 'image',
        label: tk('Image'),
        description: tk('A single image with an optional caption and link.'),
        category: 'Content',
        defaults: { image: '', alt: '', caption: '', width: 'wide', link_url: '' },
        fields: [
            { key: 'image', label: tk('Image'), kind: 'image' },
            {
                key: 'alt',
                label: tk('Alt text'),
                kind: 'text',
                hint: tk('Describes the image for screen readers and search engines.'),
            },
            { key: 'caption', label: tk('Caption'), kind: 'text' },
            { key: 'link_url', label: tk('Link'), kind: 'url' },
            {
                key: 'width',
                label: tk('Width'),
                kind: 'select',
                options: tone(['narrow', tk('Narrow')], ['wide', tk('Wide')], ['full', tk('Full width')]),
            },
        ],
    },
    {
        type: 'plans',
        label: tk('Pricing plans'),
        description: tk('Live plans and prices from a product group, with a billing period switch.'),
        category: 'Store',
        defaults: { heading: 'Choose your plan', text: '', group: '' },
        fields: [
            { key: 'heading', label: tk('Heading'), kind: 'text' },
            { key: 'text', label: tk('Text'), kind: 'textarea' },
            { key: 'group', label: tk('Product group'), kind: 'select', options: 'groups' },
        ],
    },
    {
        type: 'groups',
        label: tk('Hosting categories'),
        description: tk('Cards for each product group with its starting price.'),
        category: 'Store',
        defaults: { heading: 'Pick the hosting that fits', text: '' },
        fields: [
            { key: 'heading', label: tk('Heading'), kind: 'text' },
            { key: 'text', label: tk('Text'), kind: 'textarea' },
        ],
    },
    {
        type: 'domain_search',
        label: tk('Domain search'),
        description: tk('A domain search box with featured extension prices.'),
        category: 'Store',
        defaults: { heading: 'Find your perfect domain', text: '', show_tlds: true },
        fields: [
            { key: 'heading', label: tk('Heading'), kind: 'text' },
            { key: 'text', label: tk('Text'), kind: 'textarea' },
            { key: 'show_tlds', label: tk('Show extension prices'), kind: 'toggle' },
        ],
    },
    {
        type: 'features',
        label: tk('Features'),
        description: tk('A grid of short selling points.'),
        category: 'Marketing',
        defaults: {
            heading: 'Why choose us',
            text: '',
            columns: '3',
            style: 'cards',
            items: [
                { title: 'Fast', text: 'NVMe storage and LiteSpeed web servers.' },
                { title: 'Secure', text: 'Free SSL and malware scanning.' },
                { title: 'Supported', text: 'Real people, around the clock.' },
            ],
        },
        fields: [
            { key: 'heading', label: tk('Heading'), kind: 'text' },
            { key: 'text', label: tk('Text'), kind: 'textarea' },
            { key: 'columns', label: tk('Columns'), kind: 'select', options: tone(['2', '2'], ['3', '3'], ['4', '4']) },
            {
                key: 'style',
                label: tk('Style'),
                kind: 'select',
                options: tone(['cards', tk('Cards')], ['plain', tk('Plain')], ['tinted', tk('Tinted band')]),
            },
            {
                key: 'items',
                label: tk('Features'),
                kind: 'items',
                item: tk('feature'),
                blank: { title: 'New feature', text: '' },
                fields: [
                    { key: 'title', label: tk('Title'), kind: 'text' },
                    { key: 'text', label: tk('Text'), kind: 'textarea' },
                ],
            },
        ],
    },
    {
        type: 'testimonials',
        label: tk('Testimonials'),
        description: tk('Quotes from happy customers.'),
        category: 'Marketing',
        defaults: {
            heading: 'Loved by website owners',
            items: [
                {
                    quote: 'Migration was painless and my site is twice as fast.',
                    name: 'Alex Morgan',
                    role: 'Online store owner',
                },
            ],
        },
        fields: [
            { key: 'heading', label: tk('Heading'), kind: 'text' },
            {
                key: 'items',
                label: tk('Testimonials'),
                kind: 'items',
                item: tk('testimonial'),
                blank: { quote: '', name: '', role: '' },
                fields: [
                    { key: 'quote', label: tk('Quote'), kind: 'textarea' },
                    { key: 'name', label: tk('Name'), kind: 'text' },
                    { key: 'role', label: tk('Role or company'), kind: 'text' },
                ],
            },
        ],
    },
    {
        type: 'faq',
        label: tk('FAQ'),
        description: tk('Questions and answers that expand when clicked.'),
        category: 'Marketing',
        defaults: {
            heading: 'Frequently asked questions',
            items: [{ question: 'Your question?', answer: 'The answer.' }],
        },
        fields: [
            { key: 'heading', label: tk('Heading'), kind: 'text' },
            {
                key: 'items',
                label: tk('Questions'),
                kind: 'items',
                item: tk('question'),
                blank: { question: '', answer: '' },
                fields: [
                    { key: 'question', label: tk('Question'), kind: 'text' },
                    { key: 'answer', label: tk('Answer'), kind: 'textarea' },
                ],
            },
        ],
    },
    {
        type: 'cta',
        label: tk('Call to action'),
        description: tk('A coloured banner with a heading and a button.'),
        category: 'Marketing',
        defaults: {
            heading: 'Ready to launch?',
            text: 'Get online in minutes.',
            button_label: 'Get started',
            button_url: '/hosting/shared-hosting',
            style: 'brand',
        },
        fields: [
            { key: 'heading', label: tk('Heading'), kind: 'text' },
            { key: 'text', label: tk('Text'), kind: 'textarea' },
            ...BUTTON('button', tk('Button text'), tk('Button link')),
            {
                key: 'style',
                label: tk('Style'),
                kind: 'select',
                options: tone(['brand', tk('Brand colour')], ['dark', tk('Dark')], ['light', tk('Light')]),
            },
        ],
    },
    {
        type: 'announcements',
        label: tk('Latest news'),
        description: tk('Your most recent announcements.'),
        category: 'Content',
        defaults: { heading: 'Latest news', count: 3 },
        fields: [
            { key: 'heading', label: tk('Heading'), kind: 'text' },
            { key: 'count', label: tk('How many'), kind: 'number', min: 1, max: 6 },
        ],
    },
    {
        type: 'spacer',
        label: tk('Spacer'),
        description: tk('Empty space, optionally with a divider line.'),
        category: 'Layout',
        defaults: { size: 'md', divider: false },
        fields: [
            {
                key: 'size',
                label: tk('Height'),
                kind: 'select',
                options: tone(['sm', tk('Small')], ['md', tk('Medium')], ['lg', tk('Large')]),
            },
            { key: 'divider', label: tk('Show a divider line'), kind: 'toggle' },
        ],
    },
];

/** Display names for BlockDef['category']; translate with t() where shown. */
export const CATEGORY_LABELS: Record<BlockDef['category'], string> = {
    Layout: tk('Layout'),
    Content: tk('Content'),
    Store: tk('Store'),
    Marketing: tk('Marketing'),
};

export const blockDef = (type: string): BlockDef | undefined => BLOCKS.find((def) => def.type === type);

export function newBlock(type: BlockType): Block {
    const def = blockDef(type)!;
    return { id: Math.random().toString(36).slice(2, 12), type, data: structuredClone(def.defaults) };
}

export const str = (value: unknown): string =>
    typeof value === 'string' ? value : typeof value === 'number' || typeof value === 'boolean' ? String(value) : '';
