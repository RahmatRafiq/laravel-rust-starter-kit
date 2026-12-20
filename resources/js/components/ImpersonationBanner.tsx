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
            className="flex flex-wrap items-center justify-center gap-x-4 gap-y-2 border-b border-amber-600 bg-amber-500 px-4 py-2 text-sm text-zinc-950"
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
                className="h-7 border-zinc-950/20 bg-zinc-950 text-xs text-white hover:bg-zinc-800 hover:text-white"
            >
                <LogOut className="size-3.5" />
                {stopping ? 'Stopping...' : 'Stop impersonating'}
            </Button>
        </div>
    );
}
