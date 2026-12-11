import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { icons } from '@/components/icons';
import PanelLayout, { type NavSection } from '@/layouts/PanelLayout';
import { tk } from '@/lib/i18n';
import type { SharedProps } from '@/types';

export default function ClientLayout({ children }: { children: ReactNode }) {
    const { features } = usePage<SharedProps>().props;

    const sections: NavSection[] = [
        {
            items: [
                { label: tk('Dashboard'), href: '/client', icon: icons.home, exact: true },
                { label: tk('Services'), href: '/client/services', icon: icons.server },
                { label: tk('Domains'), href: '/client/domains', icon: icons.globe },
                { label: tk('Invoices'), href: '/client/invoices', icon: icons.invoice },
                ...(features.quotes ? [{ label: tk('Quotes'), href: '/client/quotes', icon: icons.quote }] : []),
                ...(features.tickets ? [{ label: tk('Support'), href: '/client/tickets', icon: icons.support }] : []),
                ...(features.help ? [{ label: tk('Help centre'), href: '/help', icon: icons.book }] : []),
            ],
        },
        {
            title: tk('Account'),
            items: [
                ...(features.affiliates
                    ? [{ label: tk('Affiliate program'), href: '/client/affiliate', icon: icons.gift }]
                    : []),
                { label: tk('Profile & security'), href: '/client/account', icon: icons.user },
                { label: tk('Order new services'), href: '/', icon: icons.cart, exact: true },
            ],
        },
    ];

    return (
        <PanelLayout sections={sections} home="/client" profile="/client/account">
            {children}
        </PanelLayout>
    );
}
