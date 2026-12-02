import { Head, Link, usePage } from '@inertiajs/react';
import { ChevronDown, LayoutDashboard, LogOut, Menu, Settings, X } from 'lucide-react';
import { type ReactNode, useState } from 'react';

import { AppLogo } from '@/components/AppLogo';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/utils';

interface AppLayoutProps {
    title: string;
    children: ReactNode;
}

const navItems = [
    { label: 'Dashboard', href: '/dashboard', icon: LayoutDashboard },
    { label: 'Settings', href: '/settings/profile', matchPrefix: '/settings', icon: Settings },
];

export default function AppLayout({ title, children }: AppLayoutProps) {
    const { auth } = usePage().props;
    const currentUrl = usePage().url;
    const [mobileMenuOpen, setMobileMenuOpen] = useState(false);

    const user = auth.user;
    const initials = user?.name
        .split(' ')
        .map((part) => part[0])
        .join('')
        .slice(0, 2)
        .toUpperCase();

    function isActive(href: string, matchPrefix?: string) {
        if (matchPrefix) {
            return currentUrl.startsWith(matchPrefix);
        }
        return currentUrl === href || currentUrl.startsWith(`${href}?`);
    }

    return (
        <>
            <Head title={title} />

            <div className="min-h-screen bg-muted/30">
                <header className="sticky top-0 z-30 border-b bg-background/95 backdrop-blur-xs">
                    <div className="mx-auto flex h-16 max-w-6xl items-center justify-between gap-4 px-4 sm:px-6">
                        <div className="flex items-center gap-6">
                            <Link href="/dashboard" className="flex items-center" prefetch>
                                <AppLogo />
                            </Link>

                            <nav className="hidden items-center gap-1 md:flex">
                                {navItems.map((item) => {
                                    const Icon = item.icon;
                                    const active = isActive(item.href, item.matchPrefix);

                                    return (
                                        <Link
                                            key={item.href}
                                            href={item.href}
                                            prefetch
                                            className={cn(
                                                'inline-flex items-center gap-2 rounded-md px-3 py-1.5 text-sm font-medium transition-colors',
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
                        </div>

                        <div className="flex items-center gap-2">
                            {user && (
                                <DropdownMenu>
                                    <DropdownMenuTrigger asChild>
                                        <Button variant="ghost" className="gap-2 px-2">
                                            <span className="flex size-7 items-center justify-center rounded-full bg-primary text-xs font-semibold text-primary-foreground">
                                                {initials}
                                            </span>
                                            <span className="hidden text-sm font-medium sm:inline">{user.name}</span>
                                            <ChevronDown className="size-4 text-muted-foreground" />
                                        </Button>
                                    </DropdownMenuTrigger>
                                    <DropdownMenuContent align="end" className="w-56">
                                        <DropdownMenuLabel className="font-normal">
                                            <div className="flex flex-col gap-0.5">
                                                <p className="text-sm font-medium">{user.name}</p>
                                                <p className="truncate text-xs text-muted-foreground">{user.email}</p>
                                            </div>
                                        </DropdownMenuLabel>
                                        <DropdownMenuSeparator />
                                        <DropdownMenuItem asChild>
                                            <Link href="/settings/profile" className="w-full" prefetch>
                                                <Settings />
                                                Settings
                                            </Link>
                                        </DropdownMenuItem>
                                        <DropdownMenuSeparator />
                                        <DropdownMenuItem asChild variant="destructive">
                                            <Link href="/logout" method="post" as="button" className="w-full">
                                                <LogOut />
                                                Log out
                                            </Link>
                                        </DropdownMenuItem>
                                    </DropdownMenuContent>
                                </DropdownMenu>
                            )}

                            <Button
                                type="button"
                                variant="ghost"
                                size="icon"
                                className="md:hidden"
                                onClick={() => setMobileMenuOpen((open) => !open)}
                                aria-label="Toggle navigation"
                            >
                                {mobileMenuOpen ? <X className="size-5" /> : <Menu className="size-5" />}
                            </Button>
                        </div>
                    </div>

                    {mobileMenuOpen && (
                        <div className="border-t bg-background px-4 py-3 md:hidden">
                            <nav className="flex flex-col gap-1">
                                {navItems.map((item) => {
                                    const Icon = item.icon;
                                    const active = isActive(item.href, item.matchPrefix);

                                    return (
                                        <Link
                                            key={item.href}
                                            href={item.href}
                                            prefetch
                                            onClick={() => setMobileMenuOpen(false)}
                                            className={cn(
                                                'flex items-center gap-2 rounded-md px-3 py-2 text-sm font-medium transition-colors',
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
                        </div>
                    )}
                </header>

                <main className="mx-auto max-w-6xl px-4 py-8 sm:px-6">{children}</main>
            </div>
        </>
    );
}
