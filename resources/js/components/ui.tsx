import { Link } from '@inertiajs/react';
import type {
    ButtonHTMLAttributes,
    InputHTMLAttributes,
    ReactNode,
    SelectHTMLAttributes,
    TextareaHTMLAttributes,
} from 'react';

import type { Meta } from '@/types';

import { useT } from '@/lib/i18n';

export function cx(...classes: Array<string | false | null | undefined>): string {
    return classes.filter(Boolean).join(' ');
}

type Variant = 'primary' | 'secondary' | 'ghost' | 'danger' | 'dark';

const VARIANTS: Record<Variant, string> = {
    primary: 'bg-brand-600 text-white hover:bg-brand-700 shadow-sm shadow-brand-600/20',
    secondary: 'bg-white text-ink-900 ring-1 ring-slate-200 hover:bg-slate-50',
    ghost: 'text-ink-700 hover:bg-slate-100',
    danger: 'bg-rose-600 text-white hover:bg-rose-700',
    dark: 'bg-ink-900 text-white hover:bg-black',
};

const SIZES = {
    sm: 'h-8 px-3 text-xs',
    md: 'h-10 px-4 text-sm',
    lg: 'h-12 px-6 text-base',
};

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant; size?: keyof typeof SIZES };

export function Button({ variant = 'primary', size = 'md', className, ...props }: ButtonProps) {
    return (
        <button
            {...props}
            className={cx(
                'inline-flex items-center justify-center gap-2 rounded-lg font-semibold transition disabled:cursor-not-allowed disabled:opacity-50',
                VARIANTS[variant],
                SIZES[size],
                className,
            )}
        />
    );
}

export function ButtonLink({
    href,
    variant = 'primary',
    size = 'md',
    className,
    children,
    download = false,
}: {
    href: string;
    variant?: Variant;
    size?: keyof typeof SIZES;
    className?: string;
    children: ReactNode;
    /** A file to save, such as a PDF: a plain link the browser follows, not an Inertia visit. */
    download?: boolean;
}) {
    const classes = cx(
        'inline-flex items-center justify-center gap-2 rounded-lg font-semibold transition',
        VARIANTS[variant],
        SIZES[size],
        className,
    );

    if (download) {
        return (
            <a href={href} download className={classes}>
                {children}
            </a>
        );
    }

    return (
        <Link href={href} className={classes}>
            {children}
        </Link>
    );
}

export function Card({ className, children }: { className?: string; children: ReactNode }) {
    return <div className={cx('rounded-2xl border border-slate-200 bg-white shadow-sm', className)}>{children}</div>;
}

export function CardHeader({
    title,
    description,
    actions,
}: {
    title: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
}) {
    return (
        <div className="flex flex-wrap items-start justify-between gap-3 border-b border-slate-100 px-5 py-4">
            <div>
                <h3 className="text-base font-semibold">{title}</h3>
                {description && <p className="mt-0.5 text-sm text-ink-500">{description}</p>}
            </div>
            {actions && <div className="flex items-center gap-2">{actions}</div>}
        </div>
    );
}

export function PageHeader({
    title,
    description,
    actions,
}: {
    title: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
}) {
    return (
        <div className="mb-6 flex flex-wrap items-end justify-between gap-4">
            <div>
                <h1 className="text-2xl font-bold tracking-tight">{title}</h1>
                {description && <p className="mt-1 text-sm text-ink-500">{description}</p>}
            </div>
            {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
        </div>
    );
}

const STATUS_STYLES: Record<string, string> = {
    active: 'bg-emerald-50 text-emerald-700 ring-emerald-600/20',
    open: 'bg-sky-50 text-sky-700 ring-sky-600/20',
    customer_reply: 'bg-amber-50 text-amber-700 ring-amber-600/20',
    answered: 'bg-emerald-50 text-emerald-700 ring-emerald-600/20',
    in_progress: 'bg-brand-50 text-brand-700 ring-brand-600/20',
    on_hold: 'bg-slate-100 text-slate-600 ring-slate-500/20',
    closed: 'bg-slate-100 text-slate-600 ring-slate-500/20',
    paid: 'bg-emerald-50 text-emerald-700 ring-emerald-600/20',
    accepted: 'bg-emerald-50 text-emerald-700 ring-emerald-600/20',
    approved: 'bg-emerald-50 text-emerald-700 ring-emerald-600/20',
    available: 'bg-emerald-50 text-emerald-700 ring-emerald-600/20',
    pending: 'bg-amber-50 text-amber-700 ring-amber-600/20',
    unpaid: 'bg-amber-50 text-amber-700 ring-amber-600/20',
    sent: 'bg-sky-50 text-sky-700 ring-sky-600/20',
    draft: 'bg-slate-100 text-slate-600 ring-slate-500/20',
    published: 'bg-emerald-50 text-emerald-700 ring-emerald-600/20',
    invoiced: 'bg-brand-50 text-brand-700 ring-brand-600/20',
    suspended: 'bg-orange-50 text-orange-700 ring-orange-600/20',
    overdue: 'bg-rose-50 text-rose-700 ring-rose-600/20',
    fraud: 'bg-rose-50 text-rose-700 ring-rose-600/20',
    expired: 'bg-rose-50 text-rose-700 ring-rose-600/20',
    taken: 'bg-slate-100 text-slate-600 ring-slate-500/20',
    terminated: 'bg-slate-100 text-slate-600 ring-slate-500/20',
    cancelled: 'bg-slate-100 text-slate-600 ring-slate-500/20',
    declined: 'bg-slate-100 text-slate-600 ring-slate-500/20',
    rejected: 'bg-slate-100 text-slate-600 ring-slate-500/20',
    refunded: 'bg-slate-100 text-slate-600 ring-slate-500/20',
};

export function StatusBadge({ status, className }: { status: string; className?: string }) {
    const t = useT();

    return (
        <span
            className={cx(
                'inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium capitalize ring-1 ring-inset',
                STATUS_STYLES[status] ?? 'bg-slate-100 text-slate-600 ring-slate-500/20',
                className,
            )}
        >
            {t(status.replace(/_/g, ' '))}
        </span>
    );
}

export function Field({
    label,
    error,
    hint,
    children,
    className,
    group = false,
}: {
    label?: ReactNode;
    error?: string;
    hint?: ReactNode;
    children: ReactNode;
    className?: string;
    /** For controls with buttons inside, such as the markdown editor: a `<label>` would click them. */
    group?: boolean;
}) {
    const t = useT();
    const Wrapper = group ? 'div' : 'label';

    return (
        <Wrapper className={cx('block', className)} role={group ? 'group' : undefined}>
            {label && <span className="mb-1.5 block text-sm font-medium text-ink-700">{label}</span>}
            {children}
            {hint && !error && <span className="mt-1 block text-xs text-ink-500">{hint}</span>}
            {error && <span className="mt-1 block text-xs font-medium text-rose-600">{t.message(error)}</span>}
        </Wrapper>
    );
}

const CONTROL =
    'block w-full rounded-lg border border-slate-300 bg-white px-3 text-sm text-ink-900 shadow-xs placeholder:text-slate-400 focus:border-brand-500 focus:outline-none focus:ring-2 focus:ring-brand-500/20 disabled:bg-slate-50';

export function Input({ className, ...props }: InputHTMLAttributes<HTMLInputElement>) {
    return <input {...props} className={cx(CONTROL, 'h-10', className)} />;
}

export function Select({ className, children, ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
    return (
        <select {...props} className={cx(CONTROL, 'h-10 pe-8', className)}>
            {children}
        </select>
    );
}

export function Textarea({ className, ...props }: TextareaHTMLAttributes<HTMLTextAreaElement>) {
    return <textarea {...props} className={cx(CONTROL, 'py-2', className)} />;
}

export function Checkbox({
    label,
    checked,
    onChange,
    description,
}: {
    label: ReactNode;
    checked: boolean;
    onChange: (checked: boolean) => void;
    description?: ReactNode;
}) {
    return (
        <label className="flex cursor-pointer items-start gap-3">
            <input
                type="checkbox"
                checked={checked}
                onChange={(event) => onChange(event.target.checked)}
                className="mt-0.5 size-4 rounded border-slate-300 text-brand-600 accent-brand-600"
            />
            <span>
                <span className="block text-sm font-medium text-ink-700">{label}</span>
                {description && <span className="block text-xs text-ink-500">{description}</span>}
            </span>
        </label>
    );
}

export function Table({ children }: { children: ReactNode }) {
    return (
        <div className="overflow-x-auto">
            <table className="min-w-full divide-y divide-slate-100 text-sm">{children}</table>
        </div>
    );
}

export function Th({ children, className }: { children?: ReactNode; className?: string }) {
    return (
        <th
            className={cx('px-5 py-3 text-start text-xs font-semibold tracking-wide text-ink-500 uppercase', className)}
        >
            {children}
        </th>
    );
}

export function Td({ children, className }: { children?: ReactNode; className?: string }) {
    return <td className={cx('px-5 py-3.5 align-middle', className)}>{children}</td>;
}

export function Empty({ title, description, action }: { title: string; description?: string; action?: ReactNode }) {
    return (
        <div className="flex flex-col items-center px-6 py-14 text-center">
            <div className="mb-3 grid size-12 place-items-center rounded-full bg-brand-50 text-brand-600">
                <svg viewBox="0 0 24 24" className="size-6" fill="none" stroke="currentColor" strokeWidth="1.8">
                    <path d="M4 7h16M4 12h16M4 17h10" strokeLinecap="round" />
                </svg>
            </div>
            <p className="font-semibold">{title}</p>
            {description && <p className="mt-1 max-w-sm text-sm text-ink-500">{description}</p>}
            {action && <div className="mt-4">{action}</div>}
        </div>
    );
}

export function Stat({
    label,
    value,
    hint,
    tone = 'default',
}: {
    label: string;
    value: ReactNode;
    hint?: ReactNode;
    tone?: 'default' | 'warn' | 'good';
}) {
    return (
        <Card className="p-5">
            <p className="text-sm font-medium text-ink-500">{label}</p>
            <p
                className={cx(
                    'mt-2 text-2xl font-bold tracking-tight',
                    tone === 'warn' && 'text-amber-600',
                    tone === 'good' && 'text-emerald-600',
                )}
            >
                {value}
            </p>
            {hint && <p className="mt-1 text-xs text-ink-500">{hint}</p>}
        </Card>
    );
}

export function Pagination({
    meta,
    path,
    extra = {},
}: {
    meta: Meta;
    path: string;
    extra?: Record<string, string | null | undefined>;
}) {
    const t = useT();
    if (meta.pages <= 1) {
        return null;
    }

    const href = (page: number) => {
        const params = new URLSearchParams();
        if (meta.q) params.set('q', meta.q);
        if (meta.status) params.set('status', meta.status);
        for (const [key, value] of Object.entries(extra)) if (value) params.set(key, value);
        params.set('page', String(page));
        return `${path}?${params.toString()}`;
    };

    return (
        <div className="flex items-center justify-between border-t border-slate-100 px-5 py-3 text-sm text-ink-500">
            <span>
                {t('Page :page of :pages', { page: meta.page, pages: meta.pages })} ·{' '}
                {t(':total total', { total: meta.total })}
            </span>
            <div className="flex gap-2">
                {meta.page > 1 && (
                    <ButtonLink href={href(meta.page - 1)} variant="secondary" size="sm">
                        {t('Previous')}
                    </ButtonLink>
                )}
                {meta.page < meta.pages && (
                    <ButtonLink href={href(meta.page + 1)} variant="secondary" size="sm">
                        {t('Next')}
                    </ButtonLink>
                )}
            </div>
        </div>
    );
}

export function Modal({
    open,
    onClose,
    title,
    children,
    wide,
    huge,
}: {
    open: boolean;
    onClose: () => void;
    title: string;
    children: ReactNode;
    wide?: boolean;
    huge?: boolean;
}) {
    const t = useT();
    if (!open) {
        return null;
    }

    return (
        <div className="fixed inset-0 z-50 flex items-start justify-center overflow-y-auto bg-ink-900/40 p-4 backdrop-blur-sm sm:p-10">
            <div
                className={cx(
                    'w-full rounded-2xl bg-white shadow-2xl',
                    huge ? 'max-w-5xl' : wide ? 'max-w-3xl' : 'max-w-lg',
                )}
            >
                <div className="flex items-center justify-between border-b border-slate-100 px-5 py-4">
                    <h3 className="font-semibold">{title}</h3>
                    <button
                        type="button"
                        onClick={onClose}
                        className="rounded-md p-1 text-ink-500 hover:bg-slate-100"
                        aria-label={t('Close')}
                    >
                        <svg viewBox="0 0 20 20" className="size-5" fill="currentColor">
                            <path d="M6.28 5.22a.75.75 0 0 0-1.06 1.06L8.94 10l-3.72 3.72a.75.75 0 1 0 1.06 1.06L10 11.06l3.72 3.72a.75.75 0 1 0 1.06-1.06L11.06 10l3.72-3.72a.75.75 0 0 0-1.06-1.06L10 8.94 6.28 5.22Z" />
                        </svg>
                    </button>
                </div>
                <div className="p-5">{children}</div>
            </div>
        </div>
    );
}

export function Check({ className }: { className?: string }) {
    return (
        <svg viewBox="0 0 20 20" fill="currentColor" className={cx('size-4 shrink-0', className)}>
            <path
                fillRule="evenodd"
                d="M16.704 4.153a.75.75 0 0 1 .143 1.052l-8 10.5a.75.75 0 0 1-1.127.075l-4.5-4.5a.75.75 0 0 1 1.06-1.06l3.894 3.893 7.48-9.817a.75.75 0 0 1 1.05-.143Z"
                clipRule="evenodd"
            />
        </svg>
    );
}
