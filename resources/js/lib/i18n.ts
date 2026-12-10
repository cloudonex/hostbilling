import { usePage } from '@inertiajs/react';

import type { SharedProps } from '@/types';

/**
 * Translations are keyed by their English text, so English needs none and a missing key shows English.
 * Placeholders use Laravel's `:name` style: t('Renews on :date', { date }).
 */
export type Replacements = Record<string, string | number>;

export type Translate = ((key: string, replacements?: Replacements) => string) & {
    /** Translates a message from the server, such as a validation error with the field name filled in. */
    message: (text: string | null | undefined) => string;
    locale: string;
};

/** Marks text kept in a constant as a translation key; translate it with t() where it is shown. */
export const tk = (key: string): string => key;

let active: { locale: string; messages: Record<string, string> } = { locale: 'en', messages: {} };

/** The language the page is shown in, for date formatting outside components. */
export function currentLocale(): string {
    return active.locale;
}

/**
 * Translates outside a component (in helpers such as cycleLabel), using the language of the page being
 * rendered. Components should call useT() instead.
 */
export function translate(key: string, replacements?: Replacements): string {
    return fill(active.messages[key] ?? key, replacements);
}

function fill(text: string, replacements?: Replacements): string {
    if (!replacements) return text;

    return Object.keys(replacements)
        .sort((a, b) => b.length - a.length)
        .reduce((result, name) => result.split(`:${name}`).join(String(replacements[name])), text);
}

type Pattern = { regex: RegExp; names: string[]; translation: string };
const patternCache = new WeakMap<Record<string, string>, Pattern[]>();

/** Server messages with values filled in, like "The email field is required.", match their `:attribute` key. */
function patterns(messages: Record<string, string>): Pattern[] {
    let cached = patternCache.get(messages);
    if (cached) return cached;

    // Only keys with real words besides their placeholders, most specific first, so ":item :number"
    // never swallows "The name field is required.".
    const literal = (key: string) => key.replace(/:[A-Za-z_]+/g, '').replace(/[^\p{L}]/gu, '');
    cached = Object.entries(messages)
        .filter(([key]) => /:[a-z]/i.test(key) && literal(key).length > 0)
        .sort(([a], [b]) => literal(b).length - literal(a).length)
        .map(([key, translation]) => {
            const names: string[] = [];
            const source = key
                .split(/(:[A-Za-z_]+)/)
                .map((part) => {
                    if (/^:[A-Za-z_]+$/.test(part)) {
                        names.push(part.slice(1));
                        return '(.+?)';
                    }
                    return part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
                })
                .join('');
            return { regex: new RegExp(`^${source}$`), names, translation };
        });
    patternCache.set(messages, cached);

    return cached;
}

export function translator(locale: string, messages: Record<string, string>): Translate {
    const t = ((key: string, replacements?: Replacements) => fill(messages[key] ?? key, replacements)) as Translate;

    t.locale = locale;
    t.message = (text) => {
        if (!text) return '';
        if (messages[text]) return messages[text];
        for (const pattern of patterns(messages)) {
            const match = pattern.regex.exec(text);
            if (!match) continue;
            const values: Replacements = {};
            pattern.names.forEach((name, index) => {
                const value = match[index + 1];
                // Field names arrive in lowercase ("email"); the form's own label ("Email") is usually a key.
                const label = value.charAt(0).toUpperCase() + value.slice(1);
                values[name] = messages[value] ?? messages[label] ?? value;
            });
            return fill(pattern.translation, values);
        }
        return text;
    };

    return t;
}

const english = translator('en', {});

/** The translate function for the current page's language. */
export function useT(): Translate {
    const { translations, locale } = usePage<SharedProps>().props;

    if (!translations || translations.locale !== locale?.current || translations.locale === 'en') {
        active = { locale: locale?.current ?? 'en', messages: {} };
        return locale?.current && locale.current !== 'en' ? translator(locale.current, {}) : english;
    }
    if (active.messages !== translations.messages) {
        active = translations;
    }

    return translator(translations.locale, translations.messages);
}
