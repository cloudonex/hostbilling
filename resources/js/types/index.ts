import type { TaxLine } from '@/components/TaxRows';
export type AuthUser = {
    id: number;
    name: string;
    email: string;
    role: 'client' | 'admin';
    credit: number;
};

/** A member of staff's permissions; administrators may do everything, including managing staff and roles. */
export type Access = { administrator: boolean; permissions: string[] };

export type Branding = {
    logo_url: string | null;
    logo_dark_url: string | null;
    favicon_url: string | null;
    show_name: boolean;
    primary_color: string;
    palette: Record<string, string>;
    heading_font: string;
    body_font: string;
    radius: 'sharp' | 'rounded' | 'pill';
    tagline: string;
    announcement: { text: string; url: string };
    socials: Record<'facebook' | 'x' | 'instagram' | 'linkedin' | 'youtube', string>;
    fonts_url: string;
    css: string;
};

export type SharedProps = {
    app: { name: string; currency: string; symbol: string; affiliates: boolean };
    branding: Branding;
    /** Which optional features are on; a switched-off feature's links are hidden. */
    features: Record<Feature, boolean>;
    /** `impersonator` is the administrator signed in as this client, if one is. */
    /** `access` is what a member of staff may do; clients and visitors have none. */
    auth: {
        user: AuthUser | null;
        impersonator?: { name: string } | null;
        access?: Access | null;
        /** Tickets waiting on staff, for staff who may see tickets. */
        tickets_awaiting?: number | null;
    };
    cart: string | null;
    /** The demo's sign-ins, only on a shared demo. */
    demo?: { admin: string; client: string; password: string } | null;
    errors: Record<string, string>;
    locale: {
        current: string;
        /** `rtl` for right-to-left languages such as Arabic. */
        dir: 'ltr' | 'rtl';
        default: string;
        /** The website's language switcher is on. */
        switcher: boolean;
        /** Languages visitors and clients may choose. */
        languages: Language[];
        /** Every installed language; only sent to staff. */
        all: Language[];
    };
    translations?: { locale: string; messages: Record<string, string> };
};

export type Language = { code: string; name: string };

export type Feature = 'affiliates' | 'quotes' | 'tickets' | 'help' | 'announcements' | 'credit';

export type Price = {
    product_id: number;
    cycle: string;
    price: number;
    renew_price: number;
    setup_fee: number;
    list_price: number | null;
};

export type CustomField = {
    key: string;
    label: string;
    kind: string;
    required: boolean;
    hint: string | null;
    choices: string[];
};

export type Answer = { label: string; value: string };

export type Choice = { label: string; value: string; monthly: number };

export type ProductOption = {
    id: number;
    product_id: number;
    name: string;
    kind: 'select' | 'checkbox';
    choices: Choice[];
    required: boolean;
    sort: number;
};

export type Tld = {
    id: number;
    uuid: string;
    tld: string;
    register_price: number;
    transfer_price: number;
    renew_price: number;
    registrar: string;
    epp_required: boolean;
    featured: boolean;
    enabled: boolean;
    sort: number;
};

export type Group = {
    id: number;
    uuid: string;
    name: string;
    slug: string;
    headline: string | null;
    description: string | null;
    sort: number;
    hidden: boolean;
    storefront: 'hosting' | 'store';
    /** Other languages' text, by language code. */
    translations?: Record<string, Record<string, unknown>>;
};

export function groupUrl(group: Pick<Group, 'slug' | 'storefront'>): string {
    return `/${group.storefront === 'store' ? 'store' : 'hosting'}/${group.slug}`;
}

export type ProductCard = {
    id: number;
    group_id: number;
    kind: string;
    name: string;
    slug: string;
    tagline: string | null;
    /** Safe HTML rendered from the product's markdown description. */
    description: string | null;
    features: string[];
    badge: string | null;
    free_domain: boolean;
    hosting: boolean;
    stock: number | null;
    prices: Price[];
};

export type InvoiceRow = {
    id: number;
    uuid: string;
    number: string;
    status: string;
    issue_date: string;
    due_date: string;
    total: number;
    amount_paid: number;
};

export type ServiceRow = {
    id: number;
    uuid: string;
    product: string;
    kind: string;
    domain: string | null;
    status: string;
    billing_cycle: string;
    recurring_amount: number;
    next_due_date: string | null;
};

export type DomainRow = {
    id: number;
    uuid: string;
    name: string;
    status: string;
    kind: string;
    expiry_date: string | null;
    next_due_date: string | null;
    auto_renew: boolean;
    recurring_amount: number;
    billing_cycle: string;
};

export type Meta = {
    q: string | null;
    status: string | null;
    page: number;
    per_page: number;
    total: number;
    pages: number;
};

export type ClientOption = { id: number; uuid: string; name: string; email: string };
export type ServerOption = { id: number; name: string; module: string; hostname: string };
export type ModuleInfo = { id: string; name: string; kind: string; available: boolean };

/** A menu item as the site shows it (`support::navigation::Link`). */
export type MenuLink = {
    label: string;
    /** `null` for a heading that only opens its submenu. */
    url: string | null;
    new_tab: boolean;
    children: MenuLink[];
};

export type NavProps = {
    nav: {
        header: MenuLink[];
        footer: MenuLink[];
    };
};

export type Invoice = {
    id: number;
    uuid: string;
    number: string;
    user_id: number;
    status: string;
    issue_date: string;
    due_date: string;
    paid_at: string | null;
    subtotal: number;
    discount: number;
    tax_rate: number;
    tax: number;
    taxes: TaxLine[];
    tax_note: string | null;
    tax_inclusive: boolean;
    seller_tax_id: string | null;
    customer_tax_id: string | null;
    total: number;
    amount_paid: number;
    currency: string;
    notes: string | null;
    created_at: string;
};

export type InvoiceItem = {
    id: number;
    description: string;
    quantity: number;
    unit_amount: number;
    amount: number;
    related_kind: string;
    related_id: number | null;
    period_start: string | null;
    period_end: string | null;
};

export type PaymentRow = { id: number; gateway: string; reference: string | null; amount: number; created_at: string };

export type Quote = {
    id: number;
    uuid: string;
    number: string;
    user_id: number | null;
    lead_name: string | null;
    lead_email: string | null;
    subject: string;
    status: string;
    valid_until: string;
    subtotal: number;
    discount: number;
    tax_rate: number;
    tax: number;
    taxes: TaxLine[];
    tax_note: string | null;
    tax_inclusive: boolean;
    seller_tax_id: string | null;
    customer_tax_id: string | null;
    total: number;
    notes: string | null;
    terms: string | null;
    invoice_id: number | null;
    invoice_uuid: string | null;
    created_at: string;
};

export type QuoteItem = { description: string; quantity: number; unit_amount: number; amount: number };

export type Service = {
    id: number;
    uuid: string;
    user_id: number;
    order_id: number | null;
    product_id: number;
    server_id: number | null;
    domain: string | null;
    status: string;
    billing_cycle: string;
    first_amount: number;
    recurring_amount: number;
    options: Record<string, unknown>;
    registration_date: string | null;
    next_due_date: string | null;
    username: string | null;
    dedicated_ip: string | null;
    access_details: string | null;
    suspend_reason: string | null;
    cancel_requested_at: string | null;
    cancel_reason: string | null;
    admin_notes?: string | null;
    created_at: string;
    quantity: number;
    custom_fields: Answer[];
};

export type Domain = {
    id: number;
    uuid: string;
    user_id: number;
    order_id: number | null;
    service_id: number | null;
    name: string;
    tld: string;
    kind: string;
    registrar: string;
    status: string;
    years: number;
    billing_cycle: string;
    first_amount: number;
    recurring_amount: number;
    registration_date: string | null;
    expiry_date: string | null;
    next_due_date: string | null;
    auto_renew: boolean;
    privacy: boolean;
    nameservers: string[];
    admin_notes?: string | null;
    created_at: string;
};

export type Media = {
    id: number;
    uuid: string;
    url: string;
    name: string;
    mime: string | null;
    size: number;
    disk: string;
    private: boolean;
    alt: string | null;
    created_at: string;
};
