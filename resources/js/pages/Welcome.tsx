import { Link, usePage } from '@inertiajs/react';
import { Check, ChevronRight, Copy } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { AppearanceToggle } from '@/components/AppearanceToggle';
import { AppLogo } from '@/components/AppLogo';
import { Button } from '@/components/ui/button';
import { DOCS_URL, REPO_URL } from '@/lib/constants';

import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';

interface Props {
    laravelVersion: string;
}

const CLONE_COMMAND = `git clone ${REPO_URL}.git`;

// Film-grain texture drawn with SVG noise, tiled over the page like the one on laravel.com/rust.
const GRAIN = `url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='192' height='192'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='3' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E")`;

export default function Welcome({ laravelVersion }: Props) {
    const { auth } = usePage().props;

    return (
        <div className="relative min-h-screen overflow-hidden bg-background text-muted-foreground">
            <div
                aria-hidden
                className="pointer-events-none absolute inset-x-0 bottom-0 mx-auto h-3/5 opacity-60 max-w-6xl bg-[linear-gradient(to_right,var(--border)_1px,transparent_1px),linear-gradient(to_bottom,var(--border)_1px,transparent_1px)] mask-[linear-gradient(to_bottom,transparent,black_70%)] bg-size-[48px_48px]"
            />
            <Terrain />
            <div
                aria-hidden
                className="pointer-events-none absolute inset-0 opacity-[0.06] dark:opacity-[0.08]"
                style={{ backgroundImage: GRAIN, backgroundSize: '192px 192px' }}
            />

            <div className="relative z-10 mx-auto flex min-h-screen max-w-6xl flex-col border-x border-border/60 px-4 sm:px-8">
                <header className="flex items-center justify-between gap-4 py-4">
                    <nav className="flex items-center gap-6 text-sm">
                        <AppLogo />
                        <a
                            href={DOCS_URL}
                            target="_blank"
                            rel="noreferrer"
                            className="hidden transition hover:text-foreground sm:inline"
                        >
                            Docs
                        </a>
                        <a
                            href={REPO_URL}
                            target="_blank"
                            rel="noreferrer"
                            className="hidden transition hover:text-foreground sm:inline"
                        >
                            Repository
                        </a>
                    </nav>
                    <div className="flex items-center gap-2">
                        <AppearanceToggle />
                        {auth.user ? (
                            <Button asChild size="sm">
                                <Link href="/dashboard" prefetch>
                                    Dashboard
                                    <ChevronRight />
                                </Link>
                            </Button>
                        ) : (
                            <>
                                <Button asChild variant="ghost" size="sm">
                                    <Link href="/login" prefetch>
                                        Log in
                                    </Link>
                                </Button>
                                <Button asChild size="sm">
                                    <Link href="/register" prefetch>
                                        Register
                                        <ChevronRight />
                                    </Link>
                                </Button>
                            </>
                        )}
                    </div>
                </header>

                <main className="flex flex-1 flex-col justify-start pt-[18vh] pb-16">
                    <h1 className="text-3xl font-medium tracking-tight text-foreground sm:text-4xl">
                        Laravel for Rust, ready to build on.
                    </h1>
                    <p className="mt-6 max-w-xl text-base leading-relaxed">
                        <span className="text-foreground">
                            A starter kit with authentication, users, roles, and a working CRUD demo.
                        </span>{' '}
                        Inertia, React, and Tailwind on the front; typed models, policies, and tests on the back. Learn
                        more in the{' '}
                        <a
                            href={DOCS_URL}
                            target="_blank"
                            rel="noreferrer"
                            className="text-foreground underline underline-offset-4"
                        >
                            documentation
                        </a>
                        .
                    </p>

                    <div className="mt-12 flex flex-wrap items-center justify-between gap-4">
                        <Button asChild>
                            <Link href={auth.user ? '/dashboard' : '/register'} prefetch>
                                Get started
                                <ChevronRight />
                            </Link>
                        </Button>
                        <CommandBox command={CLONE_COMMAND} />
                    </div>
                </main>

                <footer className="flex items-center justify-center gap-4 pb-6">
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
        </div>
    );
}

function CommandBox({ command }: { command: string }) {
    const [copied, setCopied] = useState(false);

    async function copy() {
        try {
            await navigator.clipboard.writeText(command);
            setCopied(true);
            setTimeout(() => setCopied(false), 2000);
        } catch {
            // Clipboard access can be denied; the command stays selectable.
        }
    }

    return (
        <div className="flex max-w-full min-w-0 items-center gap-3 border border-border/80 bg-background/80 px-4 py-2.5 font-mono text-sm backdrop-blur">
            <code className="min-w-0 overflow-x-auto whitespace-nowrap text-foreground [scrollbar-width:none]">
                <span className="text-[#F53003] select-none dark:text-[#FF4433]">$ </span>
                {command}
            </code>
            <button
                type="button"
                onClick={copy}
                className="shrink-0 transition hover:text-foreground"
                aria-label={copied ? 'Copied' : 'Copy command'}
            >
                {copied ? <Check className="size-4" /> : <Copy className="size-4" />}
            </button>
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
                    className="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20 dark:mask-[linear-gradient(to_bottom,black_30%,transparent_55%)]"
                    style={{ backgroundImage: `url(${sky})` }}
                />
            )}
            <canvas ref={canvas} aria-hidden className="pointer-events-none absolute inset-0 size-full" />
        </>
    );
}
