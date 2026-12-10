import { cx } from '@/components/ui';

/** Shows markdown the server has rendered and sanitized (`support::markdown::to_html`). */
export default function RichText({
    html,
    compact = false,
    className,
}: {
    html: string;
    compact?: boolean;
    className?: string;
}) {
    return (
        <div className={cx('rich-text', compact && 'compact', className)} dangerouslySetInnerHTML={{ __html: html }} />
    );
}
