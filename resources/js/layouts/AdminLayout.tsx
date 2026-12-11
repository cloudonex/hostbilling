import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { icons } from '@/components/icons';
import AdminSearch from '@/components/AdminSearch';
import PanelLayout, { type NavItem, type NavSection } from '@/layouts/PanelLayout';
import { type Ability, useCan } from '@/lib/access';
import { tk, useT } from '@/lib/i18n';
import type { Feature, SharedProps } from '@/types';

/** Each item names what it needs; staff see only what their role allows. */
const sections: (Omit<NavSection, 'items'> & { items: (NavItem & { can?: Ability[] })[] })[] = [
    {
        items: [{ label: tk('Dashboard'), href: '/admin', icon: icons.home, exact: true }],
    },
    {
        title: tk('Customers'),
        items: [
            { label: tk('Clients'), href: '/admin/clients', icon: icons.users, can: ['clients.view'] },
            { label: tk('Orders'), href: '/admin/orders', icon: icons.cart, can: ['orders.view'] },
            { label: tk('Services'), href: '/admin/services', icon: icons.server, can: ['services.view'] },
            { label: tk('Domains'), href: '/admin/domains', icon: icons.globe, can: ['domains.view'] },
        ],
    },
    {
        title: tk('Billing'),
        items: [
            { label: tk('Invoices'), href: '/admin/invoices', icon: icons.invoice, can: ['invoices.view'] },
            { label: tk('Quotes'), href: '/admin/quotes', icon: icons.quote, can: ['quotes.view'] },
            { label: tk('Payments'), href: '/admin/payments', icon: icons.money, can: ['invoices.view'] },
            { label: tk('Affiliates'), href: '/admin/affiliates', icon: icons.gift, can: ['affiliates.manage'] },
        ],
    },
    {
        title: tk('Support'),
        items: [
            { label: tk('Tickets'), href: '/admin/tickets', icon: icons.support, can: ['tickets.view'] },
            {
                label: tk('Departments & replies'),
                href: '/admin/ticket-departments',
                also: ['/admin/canned-replies'],
                icon: icons.menu,
                can: ['support.manage'],
            },
            {
                label: tk('Help centre'),
                href: '/admin/help-articles',
                also: ['/admin/help-categories'],
                icon: icons.book,
                can: ['help.manage'],
            },
        ],
    },
    {
        title: tk('Store'),
        items: [
            { label: tk('Products'), href: '/admin/products', icon: icons.box, can: ['catalog.manage'] },
            { label: tk('Domain pricing'), href: '/admin/tlds', icon: icons.globe, can: ['catalog.manage'] },
            { label: tk('Coupons'), href: '/admin/coupons', icon: icons.tag, can: ['catalog.manage'] },
        ],
    },
    {
        title: tk('Website'),
        items: [
            { label: tk('Pages'), href: '/admin/pages', icon: icons.page, can: ['website.manage'] },
            { label: tk('Menus'), href: '/admin/menus', icon: icons.menu, can: ['website.manage'] },
            { label: tk('Announcements'), href: '/admin/announcements', icon: icons.quote, can: ['website.manage'] },
            { label: tk('Media'), href: '/admin/media', icon: icons.image, can: ['website.manage'] },
            { label: tk('Branding'), href: '/admin/branding', icon: icons.tag, can: ['website.manage'] },
        ],
    },
    {
        title: tk('System'),
        items: [
            { label: tk('Servers & modules'), href: '/admin/servers', icon: icons.cpu, can: ['servers.manage'] },
            { label: tk('Settings'), href: '/admin/settings', icon: icons.cog, can: ['settings.manage'] },
            {
                label: tk('Staff & roles'),
                href: '/admin/staff',
                icon: icons.user,
                also: ['/admin/roles'],
                can: ['administrator'],
            },
            { label: tk('Audit log'), href: '/admin/audit-log', icon: icons.shield, can: ['audit.view'] },
        ],
    },
];

/** Admin pages that belong to a feature an administrator can switch off. */
const FEATURE_PAGES: [string, Feature][] = [
    ['/admin/quotes', 'quotes'],
    ['/admin/affiliates', 'affiliates'],
    ['/admin/tickets', 'tickets'],
    ['/admin/ticket-departments', 'tickets'],
    ['/admin/help-articles', 'help'],
    ['/admin/announcements', 'announcements'],
];

function hiddenFeature(href: string, features: SharedProps['features']): boolean {
    return FEATURE_PAGES.some(([page, feature]) => href === page && !features[feature]);
}

export default function AdminLayout({ children }: { children: ReactNode }) {
    const t = useT();
    const can = useCan();
    const { auth, features } = usePage<SharedProps>().props;
    const awaiting = auth.tickets_awaiting;
    const allowed: NavSection[] = sections
        .map((section) => ({
            ...section,
            items: section.items
                .filter((item) => !item.can || can(item.can))
                .filter((item) => !hiddenFeature(item.href, features))
                .map((item) => (item.href === '/admin/tickets' ? { ...item, count: awaiting } : item)),
        }))
        .filter((section) => section.items.length > 0);

    return (
        <PanelLayout
            sections={allowed}
            home="/admin"
            profile="/admin/profile"
            badge={t('Administration')}
            search={<AdminSearch pages={allowed.flatMap((section) => section.items)} />}
        >
            {children}
        </PanelLayout>
    );
}
