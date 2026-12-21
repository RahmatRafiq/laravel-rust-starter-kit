import { router, usePage } from '@inertiajs/react';
import { LogOut, UserCheck } from 'lucide-react';
import { useState } from 'react';

import { Button } from '@/components/ui/button';

export function ImpersonationBanner() {
    const { auth } = usePage().props;
    const [stopping, setStopping] = useState(false);

    if (!auth.impersonating || !auth.user) {
        return null;
    }

    function stopImpersonating() {
        setStopping(true);
        router.delete('/impersonation', {
            onFinish: () => setStopping(false),
        });
    }

    return (
        <div
            role="status"
            className="flex flex-wrap items-center justify-center gap-x-4 gap-y-2 border-b border-amber-200 bg-amber-100 px-4 py-2 text-sm text-amber-900 dark:border-amber-800 dark:bg-amber-950 dark:text-amber-200"
        >
            <div className="flex items-center gap-2">
                <UserCheck className="size-4 shrink-0" />
                <span>
                    You are impersonating <strong className="font-semibold">{auth.user.name}</strong> ({auth.user.email}
                    ) — signed in as <strong className="font-semibold">{auth.impersonating.name}</strong>.
                </span>
            </div>

            <Button
                type="button"
                variant="outline"
                size="sm"
                disabled={stopping}
                onClick={stopImpersonating}
                className="h-7 border-amber-300 bg-white text-xs text-amber-950 hover:bg-amber-50 dark:border-amber-700 dark:bg-amber-900 dark:text-amber-100 dark:hover:bg-amber-800"
            >
                <LogOut className="size-3.5" />
                {stopping ? 'Stopping...' : 'Stop impersonating'}
            </Button>
        </div>
    );
}
