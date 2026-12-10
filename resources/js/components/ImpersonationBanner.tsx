import { Link, usePage } from '@inertiajs/react';

import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/types';

/** Shown while an administrator is signed in as a client, with the way back to their own account. */
export default function ImpersonationBanner() {
    const t = useT();
    const { auth } = usePage<SharedProps>().props;

    if (!auth.impersonator || !auth.user) return null;

    return (
        <div className="flex flex-wrap items-center justify-center gap-x-4 gap-y-1 bg-amber-400 px-4 py-2 text-sm font-medium text-amber-950">
            <span>
                {t("You're signed in as :client (:email). Everything you do happens in their account.", {
                    client: auth.user.name,
                    email: auth.user.email,
                })}
            </span>
            <Link
                href="/impersonation"
                method="delete"
                as="button"
                className="rounded-md bg-amber-950 px-3 py-1 text-xs font-semibold text-white hover:bg-amber-900"
            >
                {t('Back to admin')}
            </Link>
        </div>
    );
}
