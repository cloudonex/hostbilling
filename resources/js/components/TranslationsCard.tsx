import { Link } from '@inertiajs/react';
import { useState } from 'react';

import MarkdownEditor from '@/components/MarkdownEditor';
import { Card, CardHeader, cx, Field, Input, Textarea } from '@/components/ui';
import { useT } from '@/lib/i18n';

/** A language admin content can be translated into (the website's offered languages, minus its default). */
export type ContentLanguage = { code: string; name: string; dir: 'ltr' | 'rtl' };

export type TranslationField = {
    key: string;
    label: string;
    /** text (default), textarea, lines (one item per line, saved as a list) or markdown. */
    kind?: 'text' | 'textarea' | 'lines' | 'markdown';
    /** For markdown: the short toolbar, as on the default-language field. */
    compact?: boolean;
    /** The default-language text, shown as the placeholder. */
    original?: string | null;
};

/** One question of a product's checkout form, by its saved key. */
export type QuestionField = { key: string; label: string; hint: string | null };

type Question = { label?: string; hint?: string };
type Version = Record<string, string | Record<string, Question>>;
/** Translations as the form edits them: lists are kept as text with one item per line. */
export type Drafts = Record<string, Version>;

/** Saved translations → form drafts. */
export function draftsFrom(saved: unknown, fields: TranslationField[]): Drafts {
    const drafts: Drafts = {};
    if (!saved || typeof saved !== 'object') return drafts;

    for (const [code, version] of Object.entries(saved as Record<string, Record<string, unknown>>)) {
        const draft: Version = {};
        for (const [key, value] of Object.entries(version ?? {})) {
            const field = fields.find((item) => item.key === key);
            if (field?.kind === 'lines' && Array.isArray(value)) draft[key] = value.join('\n');
            else if (typeof value === 'string') draft[key] = value;
            else if (key === 'fields' && value && typeof value === 'object')
                draft[key] = value as Record<string, Question>;
        }
        drafts[code] = draft;
    }

    return drafts;
}

/** Form drafts → what the server saves. Blank fields are dropped and fall back to the default text. */
export function draftsToPayload(drafts: Drafts, fields: TranslationField[]): Record<string, Record<string, unknown>> {
    const payload: Record<string, Record<string, unknown>> = {};

    for (const [code, draft] of Object.entries(drafts)) {
        const version: Record<string, unknown> = {};
        for (const [key, value] of Object.entries(draft)) {
            if (typeof value !== 'string') {
                version[key] = value;
            } else if (fields.find((field) => field.key === key)?.kind === 'lines') {
                version[key] = value
                    .split('\n')
                    .map((line) => line.trim())
                    .filter(Boolean);
            } else {
                version[key] = value;
            }
        }
        // Sent even when empty, so clearing every field removes the language's version.
        payload[code] = version;
    }

    return payload;
}

function filled(version: Version | undefined): boolean {
    return Object.values(version ?? {}).some((value) =>
        typeof value === 'string' ? value.trim() !== '' : Object.keys(value).length > 0,
    );
}

/** Tabs for editing a record's text in the website's other languages. */
export default function TranslationsCard({
    languages,
    value,
    onChange,
    fields,
    questions = [],
    flat = false,
}: {
    languages: ContentLanguage[];
    value: Drafts;
    onChange: (drafts: Drafts) => void;
    fields: TranslationField[];
    questions?: QuestionField[];
    /** Inside a modal: no card around it. */
    flat?: boolean;
}) {
    const t = useT();
    const [active, setActive] = useState(languages[0]?.code ?? '');
    const language = languages.find((item) => item.code === active) ?? languages[0];

    const body = !language ? (
        <p className={cx('text-sm text-ink-500', !flat && 'p-5')}>
            {t('To translate this content, turn on the language switcher and offer more languages in')}{' '}
            <Link href="/admin/settings/localisation" className="font-semibold text-brand-600">
                {t('Languages')}
            </Link>
            .
        </p>
    ) : (
        <div className={cx(!flat && 'p-5')}>
            <div className="mb-4 flex flex-wrap gap-1" role="tablist">
                {languages.map((item) => (
                    <button
                        key={item.code}
                        type="button"
                        role="tab"
                        aria-selected={item.code === language.code}
                        onClick={() => setActive(item.code)}
                        className={cx(
                            'inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-semibold',
                            item.code === language.code ? 'bg-ink-900 text-white' : 'text-ink-500 hover:bg-slate-100',
                        )}
                    >
                        {item.name}
                        {filled(value[item.code]) && (
                            <span className="size-1.5 rounded-full bg-emerald-500" aria-label={t('Translated')} />
                        )}
                    </button>
                ))}
            </div>
            <Version
                key={language.code}
                language={language}
                version={value[language.code] ?? {}}
                fields={fields}
                questions={questions}
                onChange={(version) => onChange({ ...value, [language.code]: version })}
            />
        </div>
    );

    if (flat) return body;

    return (
        <Card>
            <CardHeader
                title={t('Translations')}
                description={t('Blank fields show the default text. Changes are saved with the form.')}
            />
            {body}
        </Card>
    );
}

function Version({
    language,
    version,
    fields,
    questions,
    onChange,
}: {
    language: ContentLanguage;
    version: Version;
    fields: TranslationField[];
    questions: QuestionField[];
    onChange: (version: Version) => void;
}) {
    const t = useT();
    const text = (key: string) => (typeof version[key] === 'string' ? (version[key] as string) : '');
    const answers = (typeof version.fields === 'object' ? version.fields : {}) as Record<string, Question>;
    const setQuestion = (key: string, part: keyof Question, next: string) =>
        onChange({ ...version, fields: { ...answers, [key]: { ...answers[key], [part]: next } } });

    return (
        <div className="space-y-4" dir={language.dir} lang={language.code}>
            {fields.map((field) => (
                <Field key={field.key} label={field.label} group={field.kind === 'markdown'}>
                    {field.kind === 'markdown' ? (
                        <MarkdownEditor
                            compact={field.compact}
                            value={text(field.key)}
                            onChange={(next) => onChange({ ...version, [field.key]: next })}
                            placeholder={t('Leave blank to show the default text.')}
                        />
                    ) : field.kind === 'textarea' || field.kind === 'lines' ? (
                        <Textarea
                            rows={field.kind === 'lines' ? 5 : 3}
                            value={text(field.key)}
                            placeholder={field.original ?? ''}
                            onChange={(e) => onChange({ ...version, [field.key]: e.target.value })}
                        />
                    ) : (
                        <Input
                            value={text(field.key)}
                            placeholder={field.original ?? ''}
                            onChange={(e) => onChange({ ...version, [field.key]: e.target.value })}
                        />
                    )}
                </Field>
            ))}
            {questions.length > 0 && (
                <div className="space-y-3 rounded-xl border border-slate-200 p-4">
                    <p className="text-sm font-medium text-ink-700">{t('Checkout questions')}</p>
                    {questions.map((question) => (
                        <div key={question.key} className="grid gap-3 sm:grid-cols-2">
                            <Input
                                aria-label={t('Question')}
                                value={answers[question.key]?.label ?? ''}
                                placeholder={question.label}
                                onChange={(e) => setQuestion(question.key, 'label', e.target.value)}
                            />
                            <Input
                                aria-label={t('Hint')}
                                value={answers[question.key]?.hint ?? ''}
                                placeholder={question.hint ?? t('Hint')}
                                onChange={(e) => setQuestion(question.key, 'hint', e.target.value)}
                            />
                        </div>
                    ))}
                </div>
            )}
        </div>
    );
}
