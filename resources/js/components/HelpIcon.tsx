import { icons } from '@/components/icons';
import { cx } from '@/components/ui';

/** A help centre category's icon in a tinted tile. */
export default function HelpIcon({ name, className }: { name: string; className?: string }) {
    const icon = icons[name as keyof typeof icons] ?? icons.book;

    return (
        <span
            aria-hidden
            className={cx(
                'grid size-11 shrink-0 place-items-center rounded-xl bg-brand-50 text-brand-600 [&>svg]:size-6',
                className,
            )}
        >
            {icon}
        </span>
    );
}
