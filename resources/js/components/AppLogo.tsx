import { usePage } from '@inertiajs/react';

import laravel from '../../images/laravel.svg';

export function AppLogo({ className = '' }: { className?: string }) {
    const { name } = usePage().props;

    return (
        <span className={`inline-flex items-center gap-2.5 ${className}`}>
            <img src={laravel} alt={name} className="h-6 w-auto dark:invert" />
        </span>
    );
}
