import type { ReactNode } from 'react';

import { icons } from '@/components/icons';
import PanelLayout, { type NavSection } from '@/layouts/PanelLayout';
import { tk, useT } from '@/lib/i18n';

const sections: NavSection[] = [
    {
        items: [{ label: tk('Dashboard'), href: '/admin', icon: icons.home, exact: true }],
    },
    {
        title: tk('Customers'),
        items: [
            { label: tk('Clients'), href: '/admin/clients', icon: icons.users },
            { label: tk('Orders'), href: '/admin/orders', icon: icons.cart },
            { label: tk('Services'), href: '/admin/services', icon: icons.server },
            { label: tk('Domains'), href: '/admin/domains', icon: icons.globe },
        ],
    },
    {
        title: tk('Billing'),
        items: [
            { label: tk('Invoices'), href: '/admin/invoices', icon: icons.invoice },
            { label: tk('Quotes'), href: '/admin/quotes', icon: icons.quote },
            { label: tk('Payments'), href: '/admin/payments', icon: icons.money },
            { label: tk('Affiliates'), href: '/admin/affiliates', icon: icons.gift },
        ],
    },
    {
        title: tk('Store'),
        items: [
            { label: tk('Products'), href: '/admin/products', icon: icons.box },
            { label: tk('Domain pricing'), href: '/admin/tlds', icon: icons.globe },
            { label: tk('Coupons'), href: '/admin/coupons', icon: icons.tag },
        ],
    },
    {
        title: tk('Website'),
        items: [
            { label: tk('Pages'), href: '/admin/pages', icon: icons.page },
            { label: tk('Menus'), href: '/admin/menus', icon: icons.menu },
            { label: tk('Announcements'), href: '/admin/announcements', icon: icons.quote },
            { label: tk('Media'), href: '/admin/media', icon: icons.image },
            { label: tk('Branding'), href: '/admin/branding', icon: icons.tag },
        ],
    },
    {
        title: tk('System'),
        items: [
            { label: tk('Servers & modules'), href: '/admin/servers', icon: icons.cpu },
            { label: tk('Settings'), href: '/admin/settings', icon: icons.cog, exact: true },
            { label: tk('Languages'), href: '/admin/settings/localisation', icon: icons.globe },
        ],
    },
];

export default function AdminLayout({ children }: { children: ReactNode }) {
    const t = useT();

    return (
        <PanelLayout sections={sections} home="/admin" badge={t('Administration')}>
            {children}
        </PanelLayout>
    );
}
