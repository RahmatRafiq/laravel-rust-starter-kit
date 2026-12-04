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

const FEATURES = [
    {
        group: 'Accounts',
        items: [
            {
                title: 'Authentication',
                description: 'Registration, login, email verification, and rate-limited password resets.',
            },
            { title: 'Users', description: 'Create, edit, and delete accounts from a single table.' },
            {
                title: 'Roles & permissions',
                description: 'Assign roles inline; permissions decide what each role can do.',
            },
            { title: 'Settings', description: 'Profile, password, and a light, dark, or system appearance.' },
        ],
    },
    {
        group: 'Content',
        items: [
            { title: 'Posts', description: 'Drafts, publishing, and a quick preview in a side sheet.' },
            {
                title: 'Trash',
                description: 'Soft delete and restore; a daily task empties posts trashed over 30 days ago.',
            },
            { title: 'Categories', description: 'Pick or create a category inline from a searchable combobox.' },
            { title: 'Data tables', description: 'Server-side search, sorting, and pagination with expandable rows.' },
        ],
    },
    {
        group: 'Foundation',
        items: [
            {
                title: 'Policies',
                description: 'Permission-backed policies, loaded once per request and shared with the UI.',
            },
            { title: 'Inertia', description: 'React and TypeScript pages, styled with Tailwind and shadcn/ui.' },
            { title: 'Typed models', description: 'Compile-time checked queries, relationships, and factories.' },
            {
                title: 'Testing',
                description: 'Feature tests for auth, users, roles, and posts, plus the scheduled cleanup.',
            },
        ],
    },
];

// Film-grain texture drawn with SVG noise, tiled over the page like the one on laravel.com/rust.
const GRAIN = `url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='192' height='192'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='3' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E")`;

export default function Welcome({ laravelVersion }: Props) {
    const { auth } = usePage().props;

    return (
        <div className="relative min-h-screen overflow-hidden bg-background text-muted-foreground">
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
                            A community starter kit with authentication, users, roles, and a working CRUD demo.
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

                <section className="-mx-4 border-t border-border/60 bg-background sm:-mx-8">
                    <p className="max-w-3xl px-4 py-12 text-2xl font-medium tracking-tight sm:px-8 sm:text-3xl">
                        <span className="text-foreground">Start from a working app.</span> Accounts, roles, a full CRUD
                        demo, and tests, wired together the Laravel way.
                    </p>
                    {FEATURES.map(({ group, items }) => (
                        <div
                            key={group}
                            className="grid gap-6 border-t border-border/60 px-4 py-10 sm:px-8 md:grid-cols-[1fr_3fr]"
                        >
                            <h2 className="text-sm">{group}</h2>
                            <dl className="grid gap-x-12 gap-y-8 sm:grid-cols-2">
                                {items.map(({ title, description }) => (
                                    <div key={title}>
                                        <dt className="text-sm font-medium text-foreground">{title}</dt>
                                        <dd className="mt-1.5 text-sm leading-relaxed">{description}</dd>
                                    </div>
                                ))}
                            </dl>
                        </div>
                    ))}
                </section>

                <footer className="-mx-4 flex items-center justify-center gap-4 border-t border-border/60 bg-background py-6 sm:-mx-8">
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
                    className="absolute inset-x-0 top-0 h-screen bg-cover bg-top bg-no-repeat opacity-20 mask-[linear-gradient(to_bottom,black_30%,transparent_55%)]"
                    style={{ backgroundImage: `url(${sky})` }}
                />
            )}
            <canvas ref={canvas} aria-hidden className="pointer-events-none absolute inset-x-0 top-0 h-screen w-full" />
        </>
    );
}
