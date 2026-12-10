import { usePage } from '@inertiajs/react';

import type { SharedProps } from '@/types';

/** `administrator`, or a permission such as `invoices.manage`. */
export type Ability = 'administrator' | (string & {});

/** Whether the signed-in member of staff may do something; the server checks again either way. */
export function useCan(): (ability: Ability | Ability[]) => boolean {
    const access = usePage<SharedProps>().props.auth.access;

    return (ability) => {
        if (!access) return false;
        const wanted = Array.isArray(ability) ? ability : [ability];
        return wanted.some(
            (one) => access.administrator || (one !== 'administrator' && access.permissions.includes(one)),
        );
    };
}
