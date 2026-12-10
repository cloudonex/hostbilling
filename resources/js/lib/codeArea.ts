/** Which area a path belongs to for custom code; mirrors `code_area` in `src/support/settings.rs`. */
export function codeArea(path: string): 'admin' | 'portal' | 'website' {
    const under = (prefix: string) => path === prefix || path.startsWith(`${prefix}/`);
    if (under('/admin')) return 'admin';
    if (['/client', '/login', '/register', '/setup'].some(under)) return 'portal';
    return 'website';
}
