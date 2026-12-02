import { Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { AppearanceToggle } from '@/components/AppearanceToggle';
import { Button } from '@/components/ui/button';
import { DOCS_URL } from '@/lib/constants';

import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';

interface Props {
    laravelVersion: string;
}

export default function Welcome({ laravelVersion }: Props) {
    const { auth } = usePage().props;

    return (
        <div className="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-background text-muted-foreground">
            <Terrain />

            <header className="absolute inset-x-0 top-0 z-10 flex items-center justify-end gap-3 p-6">
                <AppearanceToggle />
                {auth.user ? (
                    <Button asChild variant="outline" size="sm">
                        <Link href="/dashboard" prefetch>
                            Dashboard
                        </Link>
                    </Button>
                ) : (
                    <>
                        <Button asChild variant="ghost" size="sm">
                            <Link href="/login" prefetch>
                                Log in
                            </Link>
                        </Button>
                        <Button asChild variant="outline" size="sm">
                            <Link href="/register" prefetch>
                                Register
                            </Link>
                        </Button>
                    </>
                )}
            </header>

            <footer className="absolute inset-x-0 bottom-6 flex items-center justify-center gap-4">
                <img
                    src={laravel}
                    alt="Laravel"
                    title={`Laravel for Rust v${laravelVersion}`}
                    className="h-6 w-auto opacity-65 dark:invert"
                />
                <a
                    href={DOCS_URL}
                    target="_blank"
                    rel="noreferrer"
                    className="font-medium text-muted-foreground underline decoration-muted-foreground/30 underline-offset-4 transition hover:decoration-muted-foreground text-[11px]"
                >
                    Documentation
                </a>
            </footer>
        </div>
    );
}

/** Draws the WebGPU terrain, keeping the sky image for browsers without WebGPU. */
function Terrain() {
    const canvas = useRef<HTMLCanvasElement>(null);
    const [rendering, setRendering] = useState(false);

    useEffect(() => {
        let stop: (() => void) | undefined;
        let cancelled = false;

        import('../welcome/terrain')
            .then(({ renderTerrain }) => renderTerrain(canvas.current!))
            .then((dispose) => {
                if (cancelled) return dispose();
                stop = dispose;
                setRendering(true);
            })
            .catch(() => undefined);

        return () => {
            cancelled = true;
            stop?.();
        };
    }, []);

    return (
        <>
            {!rendering && (
                <div
                    className="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20"
                    style={{ backgroundImage: `url(${sky})` }}
                />
            )}
            <canvas ref={canvas} aria-hidden className="pointer-events-none absolute inset-0 size-full" />
        </>
    );
}
