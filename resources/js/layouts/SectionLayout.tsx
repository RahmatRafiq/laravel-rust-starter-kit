import { Link, usePage } from '@inertiajs/react';
import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { Separator } from '@/components/ui/separator';
import AppLayout from '@/layouts/AppLayout';
import { cn } from '@/lib/utils';

export interface SectionNavItem {
    label: string;
    href: string;
    icon: LucideIcon;
}

interface SectionLayoutProps {
    title: string;
    heading: string;
    description: string;
    nav: SectionNavItem[];
    contentClassName?: string;
    children: ReactNode;
}

export default function SectionLayout({
    title,
    heading,
    description,
    nav,
    contentClassName,
    children,
}: SectionLayoutProps) {
    const currentUrl = usePage().url;
    // The longest matching href wins, so `/users/roles` doesn't also light up `/users`.
    const activeHref = nav
        .map((item) => item.href)
        .filter((href) => currentUrl.startsWith(href))
        .sort((a, b) => b.length - a.length)[0];

    return (
        <AppLayout title={title}>
            <div className="flex flex-col gap-6">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">{heading}</h1>
                    <p className="text-sm text-muted-foreground">{description}</p>
                </div>

                <Separator />

                <div className="flex flex-col gap-8 lg:flex-row lg:gap-12">
                    <aside className="w-full shrink-0 lg:w-48">
                        <nav className="flex flex-row gap-1 lg:flex-col">
                            {nav.map((item) => {
                                const Icon = item.icon;
                                const active = item.href === activeHref;

                                return (
                                    <Link
                                        key={item.href}
                                        href={item.href}
                                        prefetch
                                        className={cn(
                                            'inline-flex items-center gap-2 rounded-md px-3 py-2 text-sm font-medium transition-colors',
                                            active
                                                ? 'bg-accent text-accent-foreground'
                                                : 'text-muted-foreground hover:bg-accent/60 hover:text-foreground',
                                        )}
                                    >
                                        <Icon className="size-4" />
                                        {item.label}
                                    </Link>
                                );
                            })}
                        </nav>
                    </aside>

                    <div className={cn('min-w-0 flex-1', contentClassName)}>{children}</div>
                </div>
            </div>
        </AppLayout>
    );
}
