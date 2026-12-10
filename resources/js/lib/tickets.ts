import { tk } from '@/lib/i18n';

export type Ticket = {
    uuid: string;
    number: string;
    subject: string;
    department: string;
    department_id: number;
    status: string;
    priority: string;
    assigned_to: number | null;
    rating: number | null;
    last_reply_at: string;
    closed_at: string | null;
    created_at: string;
};

export type Attachment = { uuid: string; name: string; mime: string | null; size: number };

export type Message = {
    id: number;
    author_name: string;
    staff: boolean;
    internal: boolean;
    body: string;
    created_at: string;
    attachments: Attachment[];
};

export type Related = { uuid: string; kind: 'service' | 'domain'; label: string };
export type Department = { id: number; name: string; description: string | null };

export const PRIORITIES = {
    low: tk('Low'),
    medium: tk('Medium'),
    high: tk('High'),
    urgent: tk('Urgent'),
} as const;

/** Status names for menus. The badge shows the lowercase forms below. */
export const STATUSES = {
    open: tk('Open'),
    customer_reply: tk('Customer reply'),
    answered: tk('Answered'),
    in_progress: tk('In progress'),
    on_hold: tk('On hold'),
    closed: tk('Closed'),
} as const;

/** What `StatusBadge` translates, listed so the extractor keeps them. */
export const BADGE_LABELS = [
    tk('open'),
    tk('customer reply'),
    tk('answered'),
    tk('in progress'),
    tk('on hold'),
    tk('closed'),
];

export function fileSize(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
    return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

/** Statuses where the client is waiting on the staff. */
export const AWAITING = ['open', 'customer_reply'];
