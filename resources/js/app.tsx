import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { toast } from 'sonner';

import { Toaster } from './components/ui/sonner';
import { initializeTheme } from './hooks/use-appearance';
import { showFlashToast } from './lib/flash-toast';

initializeTheme();

if (typeof window !== 'undefined') {
    router.on('flash', (event) => {
        showFlashToast(event.detail.flash);
    });

    router.on('navigate', (event) => {
        if (!event.detail.page.flash?.toast && typeof event.detail.page.props.status === 'string') {
            toast.success(event.detail.page.props.status);
        }
    });
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
    withApp: (app) => (
        <>
            {app}
            <Toaster />
        </>
    ),
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
