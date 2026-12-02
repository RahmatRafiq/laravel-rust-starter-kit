import { Trash2 } from 'lucide-react';
import { createElement } from 'react';
import { toast } from 'sonner';

type ToastVariant = 'success' | 'info' | 'warning' | 'deleted' | 'error';

interface FlashToastPayload {
    message: string;
    type?: ToastVariant;
}

const DISPATCH: Record<ToastVariant, (message: string) => unknown> = {
    success: toast.success,
    info: toast.info,
    warning: toast.warning,
    deleted: (message) => toast.error(message, { icon: createElement(Trash2, { className: 'size-4' }) }),
    error: toast.error,
};

function isFlashToastPayload(value: unknown): value is FlashToastPayload {
    if (typeof value !== 'object' || value === null || !('message' in value)) {
        return false;
    }

    const message = (value as { message: unknown }).message;
    return typeof message === 'string' && message.length > 0;
}

export function showFlashToast(flash: Record<string, unknown> | undefined): void {
    const raw = flash?.toast;

    if (typeof raw === 'string' && raw.length > 0) {
        toast.success(raw);
        return;
    }

    if (isFlashToastPayload(raw)) {
        const variant = raw.type ?? 'success';
        (DISPATCH[variant] ?? toast.success)(raw.message);
    }
}
