import { useCallback, useEffect, useState } from 'react';

export type Appearance = 'light' | 'dark' | 'system';

const STORAGE_KEY = 'appearance';

function prefersDark(): boolean {
    if (typeof window === 'undefined') {
        return false;
    }
    return window.matchMedia('(prefers-color-scheme: dark)').matches;
}

export function resolveAppearance(appearance: Appearance): 'light' | 'dark' {
    if (appearance === 'system') {
        return prefersDark() ? 'dark' : 'light';
    }
    return appearance;
}

function applyTheme(appearance: Appearance): void {
    if (typeof document === 'undefined') {
        return;
    }

    const isDark = resolveAppearance(appearance) === 'dark';
    document.documentElement.classList.toggle('dark', isDark);
    document.documentElement.style.colorScheme = isDark ? 'dark' : 'light';
}

function getStoredAppearance(): Appearance {
    if (typeof window === 'undefined') {
        return 'system';
    }

    const stored = window.localStorage.getItem(STORAGE_KEY);
    if (stored === 'light' || stored === 'dark' || stored === 'system') {
        return stored;
    }
    return 'system';
}

function persistAppearance(appearance: Appearance): void {
    if (typeof window !== 'undefined') {
        window.localStorage.setItem(STORAGE_KEY, appearance);
    }
    if (typeof document !== 'undefined') {
        const maxAge = 365 * 24 * 60 * 60;
        document.cookie = `${STORAGE_KEY}=${appearance};path=/;max-age=${maxAge};SameSite=Lax`;
    }
}

export function initializeTheme(): void {
    const appearance = getStoredAppearance();
    applyTheme(appearance);

    if (typeof window === 'undefined') {
        return;
    }

    const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');
    mediaQuery.addEventListener('change', () => {
        if (getStoredAppearance() === 'system') {
            applyTheme('system');
        }
    });
}

export function useAppearance() {
    const [appearance, setAppearance] = useState<Appearance>(() => getStoredAppearance());

    const updateAppearance = useCallback((mode: Appearance) => {
        setAppearance(mode);
        persistAppearance(mode);
        applyTheme(mode);
        window.dispatchEvent(new CustomEvent<Appearance>('appearance-change', { detail: mode }));
    }, []);

    useEffect(() => {
        applyTheme(appearance);

        function handleSync(event: Event) {
            const customEvent = event as CustomEvent<Appearance>;
            if (customEvent.detail) {
                setAppearance(customEvent.detail);
            }
        }

        function handleMediaChange() {
            if (getStoredAppearance() === 'system') {
                applyTheme('system');
            }
        }

        const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');
        window.addEventListener('appearance-change', handleSync);
        mediaQuery.addEventListener('change', handleMediaChange);

        return () => {
            window.removeEventListener('appearance-change', handleSync);
            mediaQuery.removeEventListener('change', handleMediaChange);
        };
    }, [appearance]);

    return {
        appearance,
        resolvedAppearance: resolveAppearance(appearance),
        updateAppearance,
    } as const;
}
