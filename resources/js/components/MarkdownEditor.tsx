import Image from '@tiptap/extension-image';
import { TableKit } from '@tiptap/extension-table';
import { Placeholder } from '@tiptap/extensions';
import { Markdown } from '@tiptap/markdown';
import { type Editor, EditorContent, useEditor, useEditorState } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import { type ReactNode, useEffect, useRef, useState } from 'react';

import MediaPicker from '@/components/MediaPicker';
import { cx } from '@/components/ui';
import { useT } from '@/lib/i18n';
import { uploadImage } from '@/lib/upload';

type Props = {
    /** Markdown. Older content saved as HTML is accepted and comes back as markdown after the first edit. */
    value: string;
    onChange: (markdown: string) => void;
    placeholder?: string;
    /** Inline editing on the page canvas: no border, toolbar sticks to the top while scrolling. */
    bare?: boolean;
    /** A shorter toolbar for short texts such as descriptions: no headings, tables or images. */
    compact?: boolean;
    minHeight?: string;
};

const looksLikeHtml = (value: string) => /^\s*<[a-z!]/i.test(value);

/**
 * A visual editor that stores markdown, for anything admins write: descriptions, announcements,
 * page text, instructions, emails and docs. The server renders it with `support::markdown::to_html`.
 */
export default function MarkdownEditor({
    value,
    onChange,
    placeholder,
    bare = false,
    compact = false,
    minHeight = compact ? '6rem' : '10rem',
}: Props) {
    const t = useT();
    const [error, setError] = useState<string | null>(null);
    const [picking, setPicking] = useState(false);
    const [source, setSource] = useState(false);
    const onChangeRef = useRef(onChange);
    onChangeRef.current = onChange;
    // The markdown this editor last produced, so outside changes can be told apart from our own.
    const emitted = useRef(value);

    const editor = useEditor({
        immediatelyRender: false,
        extensions: [
            StarterKit.configure({
                heading: { levels: [2, 3, 4] },
                underline: false,
                link: {
                    openOnClick: false,
                    autolink: true,
                    defaultProtocol: 'https',
                    HTMLAttributes: { rel: 'noopener noreferrer', target: null },
                },
            }),
            TableKit.configure({ table: { resizable: false } }),
            Image.configure({ HTMLAttributes: { loading: 'lazy' } }),
            Placeholder.configure({ placeholder: placeholder ?? t('Start writing…') }),
            Markdown,
        ],
        content: value,
        contentType: looksLikeHtml(value) ? 'html' : 'markdown',
        editorProps: {
            attributes: {
                class: cx('rich-text focus:outline-none', bare ? 'px-1 py-2' : 'px-4 py-3'),
                style: `min-height:${minHeight}`,
            },
            handleDrop: (_view, event) => {
                const file = event.dataTransfer?.files?.[0];
                if (!file?.type.startsWith('image/') || compact) return false;
                event.preventDefault();
                void insertImage(file);
                return true;
            },
            handlePaste: (_view, event) => {
                const file = event.clipboardData?.files?.[0];
                if (!file?.type.startsWith('image/') || compact) return false;
                void insertImage(file);
                return true;
            },
        },
        onUpdate: ({ editor }) => emit(editor.isEmpty ? '' : editor.getMarkdown()),
    });

    function emit(markdown: string) {
        emitted.current = markdown;
        onChangeRef.current(markdown);
    }

    async function insertImage(file: File) {
        setError(null);
        try {
            const src = await uploadImage(file);
            editor
                ?.chain()
                .focus()
                .setImage({ src, alt: file.name.replace(/\.[^.]+$/, '') })
                .run();
        } catch (failure) {
            setError((failure as Error).message);
        }
    }

    useEffect(() => {
        if (!editor || value === emitted.current) return;
        emitted.current = value;
        editor.commands.setContent(value, {
            emitUpdate: false,
            contentType: looksLikeHtml(value) ? 'html' : 'markdown',
        });
    }, [editor, value]);

    function toggleSource() {
        if (source && editor) {
            editor.commands.setContent(emitted.current, { emitUpdate: false, contentType: 'markdown' });
        } else if (editor && looksLikeHtml(value)) {
            // Show older HTML content as the markdown it will be saved as.
            emit(editor.isEmpty ? '' : editor.getMarkdown());
        }
        setSource(!source);
    }

    return (
        <div
            className={cx(
                bare
                    ? 'rounded-lg ring-1 ring-brand-200'
                    : 'rounded-lg border border-slate-300 bg-white shadow-xs focus-within:border-brand-500 focus-within:ring-2 focus-within:ring-brand-500/20',
            )}
        >
            {editor && (
                <Toolbar
                    editor={editor}
                    sticky={bare}
                    compact={compact}
                    source={source}
                    onSource={toggleSource}
                    onImage={() => setPicking(true)}
                />
            )}
            {!compact && (
                <MediaPicker
                    open={picking}
                    onClose={() => setPicking(false)}
                    title={t('Insert an image')}
                    onSelect={(media) =>
                        editor
                            ?.chain()
                            .focus()
                            .setImage({ src: media.url, alt: media.alt ?? media.name.replace(/\.[^.]+$/, '') })
                            .run()
                    }
                />
            )}
            {error && (
                <p className="border-b border-rose-100 bg-rose-50 px-3 py-1.5 text-xs text-rose-700">
                    {t.message(error)}
                </p>
            )}
            {source ? (
                <textarea
                    value={emitted.current}
                    onChange={(event) => emit(event.target.value)}
                    spellCheck={false}
                    dir="auto"
                    aria-label={t('Markdown')}
                    className="block w-full resize-y rounded-b-lg border-0 bg-slate-50 px-4 py-3 font-mono text-sm leading-6 text-ink-900 focus:ring-0"
                    style={{ minHeight }}
                />
            ) : (
                <EditorContent editor={editor} />
            )}
        </div>
    );
}

function Toolbar({
    editor,
    sticky,
    compact,
    source,
    onSource,
    onImage,
}: {
    editor: Editor;
    sticky: boolean;
    compact: boolean;
    source: boolean;
    onSource: () => void;
    onImage: () => void;
}) {
    const state = useEditorState({
        editor,
        selector: ({ editor }) => ({
            block: editor.isActive('heading', { level: 2 })
                ? 'h2'
                : editor.isActive('heading', { level: 3 })
                  ? 'h3'
                  : editor.isActive('heading', { level: 4 })
                    ? 'h4'
                    : 'p',
            bold: editor.isActive('bold'),
            italic: editor.isActive('italic'),
            strike: editor.isActive('strike'),
            code: editor.isActive('code'),
            link: editor.isActive('link'),
            href: (editor.getAttributes('link').href as string | undefined) ?? '',
            bullet: editor.isActive('bulletList'),
            ordered: editor.isActive('orderedList'),
            quote: editor.isActive('blockquote'),
            codeBlock: editor.isActive('codeBlock'),
            table: editor.isActive('table'),
            canUndo: editor.can().undo(),
            canRedo: editor.can().redo(),
        }),
    });
    const t = useT();
    const [linking, setLinking] = useState<string | null>(null);
    const chain = () => editor.chain().focus();

    function applyLink() {
        const href = (linking ?? '').trim();
        if (href === '') chain().extendMarkRange('link').unsetLink().run();
        else chain().extendMarkRange('link').setLink({ href }).run();
        setLinking(null);
    }

    return (
        <div
            className={cx(
                'z-10 flex flex-wrap items-center gap-0.5 rounded-t-lg border-b border-slate-200 bg-white/95 px-1.5 py-1 backdrop-blur',
                sticky && 'sticky top-14',
            )}
            onMouseDown={(event) => {
                const tag = (event.target as HTMLElement).tagName;
                if (tag !== 'INPUT' && tag !== 'SELECT') event.preventDefault();
            }}
        >
            {!source && (
                <>
                    {!compact && (
                        <>
                            <select
                                aria-label={t('Text style')}
                                value={state.block}
                                onChange={(event) => {
                                    const level = Number(event.target.value.slice(1)) as 2 | 3 | 4;
                                    if (event.target.value === 'p') chain().setParagraph().run();
                                    else chain().setHeading({ level }).run();
                                }}
                                className="h-8 rounded-md border-0 bg-transparent ps-2 pe-7 text-sm font-medium text-ink-700 hover:bg-slate-100 focus:ring-0"
                            >
                                <option value="p">{t('Paragraph')}</option>
                                <option value="h2">{t('Heading')}</option>
                                <option value="h3">{t('Subheading')}</option>
                                <option value="h4">{t('Small heading')}</option>
                            </select>
                            <Divider />
                        </>
                    )}
                    <Tool label={t('Bold (⌘B)')} active={state.bold} onClick={() => chain().toggleBold().run()}>
                        <b>B</b>
                    </Tool>
                    <Tool label={t('Italic (⌘I)')} active={state.italic} onClick={() => chain().toggleItalic().run()}>
                        <i className="font-serif">I</i>
                    </Tool>
                    <Tool label={t('Strikethrough')} active={state.strike} onClick={() => chain().toggleStrike().run()}>
                        <s>S</s>
                    </Tool>
                    <Tool label={t('Inline code')} active={state.code} onClick={() => chain().toggleCode().run()}>
                        <Icon d="m8 8-4 4 4 4M16 8l4 4-4 4" />
                    </Tool>
                    <Tool label={t('Link (⌘K)')} active={state.link} onClick={() => setLinking(state.href)}>
                        <Icon d="M10 13a5 5 0 0 0 7.07 0l2.83-2.83a5 5 0 0 0-7.07-7.07L11.5 4.5M14 11a5 5 0 0 0-7.07 0L4.1 13.83a5 5 0 0 0 7.07 7.07L12.5 19.5" />
                    </Tool>
                    <Divider />
                    <Tool
                        label={t('Bulleted list')}
                        active={state.bullet}
                        onClick={() => chain().toggleBulletList().run()}
                    >
                        <Icon d="M9 6h11M9 12h11M9 18h11M4.5 6h.01M4.5 12h.01M4.5 18h.01" />
                    </Tool>
                    <Tool
                        label={t('Numbered list')}
                        active={state.ordered}
                        onClick={() => chain().toggleOrderedList().run()}
                    >
                        <Icon d="M10 6h10M10 12h10M10 18h10M4 5l1-1v4M4 14.5a1 1 0 1 1 1.6.8L4 17h2" />
                    </Tool>
                    <Tool label={t('Quote')} active={state.quote} onClick={() => chain().toggleBlockquote().run()}>
                        <Icon d="M7 7h4v4c0 3-1.5 5-4 6M14 7h4v4c0 3-1.5 5-4 6" />
                    </Tool>
                    {!compact && (
                        <>
                            <Tool
                                label={t('Code block')}
                                active={state.codeBlock}
                                onClick={() => chain().toggleCodeBlock().run()}
                            >
                                <Icon d="M4 4h16v16H4zM9 10l-2 2 2 2M15 10l2 2-2 2" />
                            </Tool>
                            <Divider />
                            <Tool
                                label={state.table ? t('Remove table') : t('Insert table')}
                                active={state.table}
                                onClick={() =>
                                    state.table
                                        ? chain().deleteTable().run()
                                        : chain().insertTable({ rows: 3, cols: 3, withHeaderRow: true }).run()
                                }
                            >
                                <Icon d="M4 5h16v14H4zM4 10h16M4 15h16M10 5v14" />
                            </Tool>
                            {state.table && (
                                <>
                                    <Tool label={t('Add row')} onClick={() => chain().addRowAfter().run()}>
                                        <Icon d="M4 6h16M4 12h16M12 15v6M9 18h6" />
                                    </Tool>
                                    <Tool label={t('Add column')} onClick={() => chain().addColumnAfter().run()}>
                                        <Icon d="M6 4v16M12 4v16M15 12h6M18 9v6" />
                                    </Tool>
                                    <Tool label={t('Delete row')} onClick={() => chain().deleteRow().run()}>
                                        <Icon d="M4 6h16M4 12h16M9 18h6" />
                                    </Tool>
                                    <Tool label={t('Delete column')} onClick={() => chain().deleteColumn().run()}>
                                        <Icon d="M6 4v16M12 4v16M15 12h6" />
                                    </Tool>
                                </>
                            )}
                            <Tool label={t('Insert image')} onClick={onImage}>
                                <Icon d="M4 5h16v14H4zM4 15l4-4 4 4 3-3 5 5M15.5 9.5h.01" />
                            </Tool>
                            <Tool label={t('Divider line')} onClick={() => chain().setHorizontalRule().run()}>
                                <Icon d="M4 12h16" />
                            </Tool>
                        </>
                    )}
                </>
            )}
            <span className="ms-auto flex items-center">
                {!source && (
                    <>
                        <Tool label={t('Undo (⌘Z)')} disabled={!state.canUndo} onClick={() => chain().undo().run()}>
                            <Icon d="M9 14 4 9l5-5M4 9h11a5 5 0 0 1 0 10h-3" />
                        </Tool>
                        <Tool label={t('Redo (⇧⌘Z)')} disabled={!state.canRedo} onClick={() => chain().redo().run()}>
                            <Icon d="m15 14 5-5-5-5M20 9H9a5 5 0 0 0 0 10h3" />
                        </Tool>
                    </>
                )}
                <button
                    type="button"
                    onClick={onSource}
                    aria-pressed={source}
                    title={source ? t('Back to the visual editor') : t('Edit the markdown source')}
                    className={cx(
                        'ms-1 h-8 rounded-md px-2 text-xs font-semibold',
                        source ? 'bg-brand-50 text-brand-700' : 'text-ink-500 hover:bg-slate-100',
                    )}
                >
                    {source ? t('Visual') : t('Markdown')}
                </button>
            </span>
            {linking !== null && (
                <form
                    className="flex w-full items-center gap-2 border-t border-slate-100 px-1 pt-1.5 pb-0.5"
                    onSubmit={(event) => {
                        event.preventDefault();
                        applyLink();
                    }}
                >
                    <input
                        autoFocus
                        value={linking}
                        onChange={(event) => setLinking(event.target.value)}
                        onKeyDown={(event) => event.key === 'Escape' && setLinking(null)}
                        placeholder={t('https://example.com or /hosting/vps')}
                        className="h-8 flex-1 rounded-md border border-slate-300 px-2 text-sm focus:border-brand-500 focus:outline-none"
                    />
                    <button type="submit" className="h-8 rounded-md bg-brand-600 px-3 text-xs font-semibold text-white">
                        {linking.trim() === '' ? t('Remove link') : t('Apply')}
                    </button>
                    <button type="button" onClick={() => setLinking(null)} className="h-8 px-2 text-xs text-ink-500">
                        {t('Cancel')}
                    </button>
                </form>
            )}
        </div>
    );
}

function Tool({
    label,
    active,
    disabled,
    onClick,
    children,
}: {
    label: string;
    active?: boolean;
    disabled?: boolean;
    onClick: () => void;
    children: ReactNode;
}) {
    return (
        <button
            type="button"
            title={label}
            aria-label={label}
            aria-pressed={active}
            disabled={disabled}
            onClick={onClick}
            className={cx(
                'grid size-8 place-items-center rounded-md text-sm text-ink-700 transition hover:bg-slate-100 disabled:opacity-30 disabled:hover:bg-transparent',
                active && 'bg-brand-50 text-brand-700 hover:bg-brand-100',
            )}
        >
            {children}
        </button>
    );
}

function Icon({ d }: { d: string }) {
    return (
        <svg
            viewBox="0 0 24 24"
            className="size-4"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
        >
            <path d={d} />
        </svg>
    );
}

function Divider() {
    return <span className="mx-1 h-5 w-px bg-slate-200" />;
}
