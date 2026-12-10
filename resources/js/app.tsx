import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import type { Page } from '@inertiajs/core';

import type { Branding } from '@/types';

/** Keeps the theme variables in step when branding changes without a full page load (e.g. after saving it). */
function applyBranding(branding: Branding | undefined) {
    if (!branding || typeof document === 'undefined') return;
    const root = document.documentElement;
    if (root.dataset.brandCss === branding.css) return;
    root.setAttribute('style', branding.css);
    root.dataset.brandCss = branding.css;
    document.querySelector('meta[name="theme-color"]')?.setAttribute('content', branding.primary_color);
    const icon = document.querySelector<HTMLLinkElement>('link[rel="icon"]');
    if (icon) icon.href = branding.favicon_url ?? '/favicon.ico';
    const fonts = document.querySelector<HTMLLinkElement>('link[href^="https://fonts.bunny.net/css"]');
    if (fonts && fonts.href !== branding.fonts_url) fonts.href = branding.fonts_url;
}

let appName = 'CloudOnex HostBilling';

void createInertiaApp({
    serverHead: true,
    title: (title) => (title ? `${title} | ${appName}` : appName),
    progress: {
        color: 'var(--color-brand-500)',
    },
});

if (typeof document !== 'undefined') {
    // `navigate` misses visits that redirect back to the same URL (such as switching language), so sync on `success` too.
    const sync = (page: Page) => {
        const props = page.props as { app?: { name: string }; branding?: Branding };
        appName = props.app?.name ?? appName;
        // Translations are cached on the client; fetch the new language's after a switch.
        const { locale, translations } = page.props as {
            locale?: { current: string; dir?: string };
            translations?: { locale: string };
        };
        if (locale && translations && translations.locale !== locale.current) {
            router.reload({ only: ['translations'], headers: { 'X-Refresh-Translations': '1' } });
        }
        document.documentElement.lang = locale?.current ?? 'en';
        document.documentElement.dir = locale?.dir ?? 'ltr';
        // The Arabic font is linked on every page but only applied while the page is right-to-left.
        document.querySelector('link[data-rtl-font]')?.setAttribute('media', locale?.dir === 'rtl' ? 'all' : 'not all');
        applyBranding(props.branding);
    };
    router.on('navigate', (event) => sync(event.detail.page));
    router.on('success', (event) => sync(event.detail.page));
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
