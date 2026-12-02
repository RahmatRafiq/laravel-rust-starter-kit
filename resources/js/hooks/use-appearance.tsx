import { useCallback, useEffect, useState } from 'react';

export type Appearance = 'light' | 'dark' | 'system';

const STORAGE_KEY = 'appearance';
const CHANGE_EVENT = 'appearance-change';

function prefersDark(): boolean {
    return typeof window !== 'undefined' && window.matchMedia('(prefers-color-scheme: dark)').matches;
}

function getStoredAppearance(): Appearance {
    if (typeof window === 'undefined') {
        return 'system';
    }
    const stored = window.localStorage.getItem(STORAGE_KEY);
    return stored === 'light' || stored === 'dark' || stored === 'system' ? stored : 'system';
}

function applyTheme(appearance: Appearance): void {
    if (typeof document === 'undefined') {
        return;
    }

    const isDark = appearance === 'dark' || (appearance === 'system' && prefersDark());
    document.documentElement.classList.toggle('dark', isDark);
    document.documentElement.style.colorScheme = isDark ? 'dark' : 'light';
}

export function initializeTheme(): void {
    applyTheme(getStoredAppearance());

    if (typeof window === 'undefined') {
        return;
    }

    window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => {
        if (getStoredAppearance() === 'system') {
            applyTheme('system');
        }
    });
}

export function useAppearance() {
    const [appearance, setAppearance] = useState<Appearance>('system');

    const updateAppearance = useCallback((mode: Appearance) => {
        setAppearance(mode);
        window.localStorage.setItem(STORAGE_KEY, mode);
        document.cookie = `${STORAGE_KEY}=${mode};path=/;max-age=31536000;SameSite=Lax`;
        applyTheme(mode);
        window.dispatchEvent(new CustomEvent<Appearance>(CHANGE_EVENT, { detail: mode }));
    }, []);

    useEffect(() => {
        setAppearance(getStoredAppearance());

        function handleSync(event: Event) {
            const detail = (event as CustomEvent<Appearance>).detail;
            if (detail) {
                setAppearance(detail);
            }
        }

        window.addEventListener(CHANGE_EVENT, handleSync);
        return () => window.removeEventListener(CHANGE_EVENT, handleSync);
    }, []);

    return { appearance, updateAppearance } as const;
}
