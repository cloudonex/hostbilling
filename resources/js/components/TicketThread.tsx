import { type FormEvent, type ReactNode, useRef } from 'react';

import { icons } from '@/components/icons';
import { Button, cx, Field, Textarea } from '@/components/ui';
import { formatDateTime } from '@/lib/format';
import { useT } from '@/lib/i18n';
import { fileSize, type Message, PRIORITIES } from '@/lib/tickets';

/** The conversation, oldest first. `base` is the ticket's address, for attachment links. */
export function TicketThread({
    messages,
    base,
    viewer,
}: {
    messages: Message[];
    base: string;
    viewer: 'client' | 'staff';
}) {
    const t = useT();

    return (
        <ol className="space-y-4">
            {messages.map((message) => {
                const ours = viewer === 'staff' ? message.staff : !message.staff;

                return (
                    <li
                        key={message.id}
                        className={cx(
                            'rounded-xl border p-5',
                            message.internal
                                ? 'border-amber-200 bg-amber-50'
                                : ours
                                  ? 'border-slate-200 bg-white'
                                  : 'border-brand-100 bg-brand-50/50',
                        )}
                    >
                        <div className="mb-3 flex flex-wrap items-center justify-between gap-2 text-sm">
                            <div className="flex items-center gap-2">
                                <span className="font-semibold">{message.author_name}</span>
                                {message.staff && (
                                    <span className="rounded-full bg-brand-100 px-2 py-0.5 text-xs font-semibold text-brand-700">
                                        {t('Staff')}
                                    </span>
                                )}
                                {message.internal && (
                                    <span className="rounded-full bg-amber-100 px-2 py-0.5 text-xs font-semibold text-amber-800">
                                        {t('Internal note')}
                                    </span>
                                )}
                            </div>
                            <time className="text-xs text-ink-500" dateTime={message.created_at}>
                                {formatDateTime(message.created_at)}
                            </time>
                        </div>
                        <div className="text-sm leading-relaxed break-words whitespace-pre-wrap text-ink-900">
                            {message.body}
                        </div>
                        {message.attachments.length > 0 && (
                            <ul className="mt-4 flex flex-wrap gap-2">
                                {message.attachments.map((attachment) => (
                                    <li key={attachment.uuid}>
                                        <a
                                            href={`${base}/attachments/${attachment.uuid}`}
                                            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-ink-700 hover:border-brand-300 hover:text-brand-700"
                                        >
                                            <span className="size-3.5">{icons.paperclip}</span>
                                            {attachment.name}
                                            <span className="text-slate-400">{fileSize(attachment.size)}</span>
                                        </a>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </li>
                );
            })}
        </ol>
    );
}

/** The message box with optional files; the caller owns the form state. */
export function MessageFields({
    message,
    onMessage,
    files,
    onFiles,
    errors,
    allowFiles,
    maxFiles,
    maxMb,
    label,
    rows = 6,
    tools,
}: {
    message: string;
    onMessage: (message: string) => void;
    files: File[];
    onFiles: (files: File[]) => void;
    errors: Partial<Record<string, string>>;
    allowFiles: boolean;
    maxFiles: number;
    maxMb: number;
    label?: string;
    rows?: number;
    /** Controls beside the file picker, such as canned replies. */
    tools?: ReactNode;
}) {
    const t = useT();
    const input = useRef<HTMLInputElement>(null);
    const fileError = errors.attachments ?? Object.entries(errors).find(([key]) => key.startsWith('attachments.'))?.[1];

    return (
        <div className="space-y-3">
            <Field label={label ?? t('Message')} error={errors.message}>
                <Textarea rows={rows} value={message} onChange={(event) => onMessage(event.target.value)} />
            </Field>
            <div className="flex flex-wrap items-center gap-3">
                {allowFiles && (
                    <>
                        <input
                            ref={input}
                            type="file"
                            multiple
                            className="sr-only"
                            accept=".png,.jpg,.jpeg,.gif,.webp,.pdf,.txt,.log,.csv,.zip,.doc,.docx,.xls,.xlsx"
                            onChange={(event) => {
                                onFiles([...files, ...Array.from(event.target.files ?? [])].slice(0, maxFiles));
                                event.target.value = '';
                            }}
                        />
                        <Button
                            type="button"
                            variant="secondary"
                            size="sm"
                            disabled={files.length >= maxFiles}
                            onClick={() => input.current?.click()}
                        >
                            <span className="size-4">{icons.paperclip}</span>
                            {t('Attach files')}
                        </Button>
                        <span className="text-xs text-ink-500">
                            {t('Up to :count files, :size MB each.', { count: maxFiles, size: maxMb })}
                        </span>
                    </>
                )}
                {tools}
            </div>
            {files.length > 0 && (
                <ul className="flex flex-wrap gap-2">
                    {files.map((file, index) => (
                        <li
                            key={`${file.name}-${index}`}
                            className="inline-flex items-center gap-2 rounded-lg bg-slate-100 px-2.5 py-1 text-xs"
                        >
                            {file.name} <span className="text-slate-400">{fileSize(file.size)}</span>
                            <button
                                type="button"
                                aria-label={t('Remove :name', { name: file.name })}
                                className="font-bold text-ink-500 hover:text-rose-600"
                                onClick={() => onFiles(files.filter((_, other) => other !== index))}
                            >
                                ×
                            </button>
                        </li>
                    ))}
                </ul>
            )}
            {fileError && <p className="text-xs font-medium text-rose-600">{t.message(fileError)}</p>}
        </div>
    );
}

export function PriorityBadge({ priority }: { priority: string }) {
    const t = useT();
    const styles: Record<string, string> = {
        low: 'text-ink-500',
        medium: 'text-ink-700',
        high: 'text-amber-700',
        urgent: 'text-rose-700',
    };

    return (
        <span className={cx('text-xs font-semibold', styles[priority])}>
            {t(PRIORITIES[priority as keyof typeof PRIORITIES] ?? priority)}
        </span>
    );
}

export type Submit = (event: FormEvent) => void;
