import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { useT } from '@/lib/i18n';

export default function Flash() {
    const { flash } = usePage();
    const t = useT();
    const success = typeof flash.success === 'string' ? flash.success : null;
    const error = typeof flash.error === 'string' ? flash.error : null;
    const [visible, setVisible] = useState(true);

    useEffect(() => {
        setVisible(true);
        const timer = setTimeout(() => setVisible(false), 6000);
        return () => clearTimeout(timer);
    }, [success, error]);

    if (!visible || (!success && !error)) {
        return null;
    }

    return (
        <div className="fixed end-4 bottom-4 z-50 max-w-sm" role="status">
            <div
                className={
                    error
                        ? 'rounded-xl bg-rose-600 px-4 py-3 text-sm font-medium text-white shadow-lg'
                        : 'rounded-xl bg-ink-900 px-4 py-3 text-sm font-medium text-white shadow-lg'
                }
            >
                {t.message(error ?? success)}
            </div>
        </div>
    );
}
