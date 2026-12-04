import { type ClassValue, clsx } from 'clsx';
import { twMerge } from 'tailwind-merge';

export function cn(...inputs: ClassValue[]) {
    return twMerge(clsx(inputs));
}

/** Formats a server timestamp in the viewer's locale and time zone. */
export function formatDate(value: string, { withTime = false } = {}) {
    return new Intl.DateTimeFormat(undefined, {
        dateStyle: 'medium',
        timeStyle: withTime ? 'short' : undefined,
    }).format(new Date(value));
}
