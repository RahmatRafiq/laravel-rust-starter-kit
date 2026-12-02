import type { RequestPayload } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { toast } from 'sonner';

export function inlineCreate(url: string, data: RequestPayload, onError?: () => void): Promise<void> {
    return new Promise((resolve) => {
        router.post(url, data, {
            preserveScroll: true,
            onError: (errors) => {
                onError?.();
                const firstError = Object.values(errors)[0];
                toast.error(typeof firstError === 'string' ? firstError : 'Failed to create item.');
            },
            onFinish: () => resolve(),
        });
    });
}
