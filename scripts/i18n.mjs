#!/usr/bin/env node
// Collects every translation key the app uses into lang/en.json and reports what each language is missing.
//
//   node scripts/i18n.mjs            refresh lang/en.json, prune keys no longer used, list missing counts
//   node scripts/i18n.mjs --missing  print the missing keys of every language as JSON
//
// Keys are English text passed to t()/tk() in React and t()/t_with()/tk() in Rust, plus the framework's
// validation messages listed below.
import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const root = new URL('..', import.meta.url).pathname;

const FRAMEWORK = [
    'The :attribute field is required.',
    'The :attribute field must be a valid email address.',
    'The :attribute field must be at least :min characters.',
    'The :attribute field must not be greater than :max characters.',
    'The :attribute field must be at least :min.',
    'The :attribute field must not be greater than :max.',
    'The :attribute field must be between :min and :max.',
    'The :attribute field confirmation does not match.',
    'The :attribute has already been taken.',
    'The :attribute field must be a valid URL.',
    'The :attribute field must be an integer.',
    'The :attribute field must be a number.',
    'The :attribute field must be an image.',
    'The :attribute field must be a file.',
    'The :attribute field must be accepted.',
    'The :attribute field is invalid.',
    'The :attribute field format is invalid.',
    'The :attribute field must be a valid date.',
    'The :attribute field must be true or false.',
    'The :attribute field must have at least :min items.',
    'The :attribute field must not have more than :max items.',
    'The :attribute field must be a valid hexadecimal color.',
    'The :attribute field has a duplicate value.',
    'The password is incorrect.',
    'These credentials do not match our records.',
    'This action is unauthorized.',
];

function files(dir, extensions, found = []) {
    for (const name of readdirSync(dir)) {
        const path = join(dir, name);
        if (statSync(path).isDirectory()) files(path, extensions, found);
        else if (extensions.some((extension) => name.endsWith(extension))) found.push(path);
    }
    return found;
}

const unescape = (text, quote) => text.replace(new RegExp(`\\\\${quote}`, 'g'), quote).replace(/\\\\/g, '\\');

const keys = new Set(FRAMEWORK);
for (const path of files(join(root, 'resources/js'), ['.ts', '.tsx'])) {
    const source = readFileSync(path, 'utf8');
    for (const match of source.matchAll(/\b(?:t|tk|translate)\(\s*'((?:[^'\\\n]|\\.)*)'/g))
        keys.add(unescape(match[1], "'"));
    for (const match of source.matchAll(/\b(?:t|tk|translate)\(\s*"((?:[^"\\\n]|\\.)*)"/g))
        keys.add(unescape(match[1], '"'));
}
for (const path of files(join(root, 'src'), ['.rs'])) {
    const source = readFileSync(path, 'utf8');
    for (const match of source.matchAll(/\b(?:t|t_with|tk)\(\s*"((?:[^"\\]|\\.)*)"/g)) {
        keys.add(unescape(match[1], '"').replace(/\\n/g, '\n'));
    }
}
keys.delete('');

const sorted = [...keys].sort((a, b) => a.localeCompare(b));
const english = { _language: 'English', ...Object.fromEntries(sorted.map((key) => [key, key])) };
writeFileSync(join(root, 'lang/en.json'), `${JSON.stringify(english, null, 4)}\n`);

const missing = {};
for (const file of readdirSync(join(root, 'lang')).filter((name) => name.endsWith('.json') && name !== 'en.json')) {
    const code = file.replace('.json', '');
    const path = join(root, 'lang', file);
    const messages = JSON.parse(readFileSync(path, 'utf8'));
    // Keep the file in step: drop keys the app no longer uses, keep the order of en.json.
    const kept = {
        _language: messages._language ?? code,
        ...(messages._direction ? { _direction: messages._direction } : {}),
    };
    for (const key of sorted) if (messages[key]) kept[key] = messages[key];
    writeFileSync(path, `${JSON.stringify(kept, null, 4)}\n`);
    missing[code] = sorted.filter((key) => !messages[key]);
}

if (process.argv.includes('--missing')) {
    console.log(JSON.stringify(missing, null, 2));
} else {
    console.log(`${sorted.length} keys in lang/en.json`);
    for (const [code, list] of Object.entries(missing)) console.log(`  ${code}: ${list.length} missing`);
}
