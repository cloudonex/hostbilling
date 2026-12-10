import { translate } from '@/lib/i18n';
import type { Media } from '@/types';

function xsrfToken(): string {
    const match = document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/);
    return match ? decodeURIComponent(match[1]) : '';
}

const HEADERS = () => ({
    Accept: 'application/json',
    'X-XSRF-TOKEN': xsrfToken(),
    'X-Requested-With': 'XMLHttpRequest',
});

/** Adds a file to the media library. Private files are for paid downloads and get no public URL. */
export async function uploadFile(file: File, options: { private?: boolean } = {}): Promise<Media> {
    const body = new FormData();
    body.append('file', file);
    if (options.private) body.append('private', 'true');

    const response = await fetch('/admin/media', {
        method: 'POST',
        body,
        headers: HEADERS(),
        credentials: 'same-origin',
    });
    if (response.status === 413) {
        throw new Error(translate(':name is too large to upload.', { name: file.name }));
    }
    const json = (await response.json().catch(() => ({}))) as Partial<Media> & {
        errors?: Record<string, string>;
        message?: string;
    };

    if (!response.ok || !json.id) {
        throw new Error(
            Object.values(json.errors ?? {})[0] ??
                json.message ??
                translate(':name could not be uploaded.', { name: file.name }),
        );
    }

    return json as Media;
}

/** Uploads an image to the media library and returns its public URL. */
export async function uploadImage(file: File): Promise<string> {
    return (await uploadFile(file)).url;
}

export type LibraryPage = { items: Media[]; has_more: boolean; max_megabytes: number };

export async function fetchLibrary(params: { q?: string; kind?: string; page?: number }): Promise<LibraryPage> {
    const query = new URLSearchParams();
    if (params.q) query.set('q', params.q);
    if (params.kind) query.set('kind', params.kind);
    query.set('page', String(params.page ?? 1));

    const response = await fetch(`/admin/media-library?${query.toString()}`, {
        headers: HEADERS(),
        credentials: 'same-origin',
    });
    if (!response.ok) throw new Error(translate('The media library could not be loaded.'));

    return (await response.json()) as LibraryPage;
}

export async function fetchUsage(key: string): Promise<string[]> {
    const response = await fetch(`/admin/media-library/${key}`, { headers: HEADERS(), credentials: 'same-origin' });
    if (!response.ok) return [];

    return ((await response.json()) as { used: string[] }).used;
}

export function pickImage(): Promise<File | null> {
    return new Promise((resolve) => {
        const input = document.createElement('input');
        input.type = 'file';
        input.accept = 'image/png,image/jpeg,image/gif,image/webp';
        input.onchange = () => resolve(input.files?.[0] ?? null);
        input.click();
    });
}

export function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
    return `${(bytes / 1024 / 1024 / 1024).toFixed(2)} GB`;
}

export function isImage(media: Pick<Media, 'mime'>): boolean {
    return Boolean(media.mime?.startsWith('image/'));
}
