import { Head, Link, usePage } from '@inertiajs/react';
import {
    BookOpen,
    ChevronsUpDown,
    Code2,
    FileText,
    LayoutDashboard,
    LogOut,
    type LucideIcon,
    Menu,
    PanelLeftClose,
    PanelLeftOpen,
    Settings,
    ShieldAlert,
    ShieldCheck,
    Users,
    X,
} from 'lucide-react';
import { type ReactNode, useState } from 'react';

import { AppearanceToggle } from '@/components/AppearanceToggle';
import { ImpersonationBanner } from '@/components/ImpersonationBanner';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { DOCS_URL, REPO_URL } from '@/lib/constants';
import { cn } from '@/lib/utils';
import type { User } from '@/types';

interface AppLayoutProps {
    title: string;
    children: ReactNode;
}

interface NavItem {
    label: string;
    href: string;
    matchPrefixes?: string[];
    icon: LucideIcon;
}

const externalNav = [
    { label: 'Repository', href: REPO_URL, icon: Code2 },
    { label: 'Documentation', href: DOCS_URL, icon: BookOpen },
];

export default function AppLayout({ title, children }: AppLayoutProps) {
    const { name, auth } = usePage().props;
    const currentUrl = usePage().url;
    const [collapsed, setCollapsed] = useState(false);
    const [mobileOpen, setMobileOpen] = useState(false);

    const user = auth.user;
    const primaryNav: NavItem[] = [
        { label: 'Dashboard', href: '/dashboard', icon: LayoutDashboard },
        { label: 'Posts Demo', href: '/posts', matchPrefixes: ['/posts', '/categories'], icon: FileText },
        ...(auth.permissions?.roles.view
            ? [{ label: 'Roles & Permissions', href: '/roles', matchPrefixes: ['/roles'], icon: ShieldCheck }]
            : []),
        ...(auth.permissions?.users.view
            ? [{ label: 'Users', href: '/users', matchPrefixes: ['/users'], icon: Users }]
            : []),
        ...(auth.permissions?.security.view
            ? [{ label: 'Security', href: '/security', matchPrefixes: ['/security'], icon: ShieldAlert }]
            : []),
        { label: 'Settings', href: '/settings/profile', matchPrefixes: ['/settings'], icon: Settings },
    ];

    const initials = user?.name
        .split(' ')
        .map((part) => part[0])
        .join('')
        .slice(0, 2)
        .toUpperCase();

    function isActive(href: string, matchPrefixes?: string[]) {
        if (matchPrefixes) {
            return matchPrefixes.some((prefix) => currentUrl.startsWith(prefix));
        }
        return currentUrl === href || currentUrl.startsWith(`${href}?`);
    }

    return (
        <>
            <Head title={title} />

            <ImpersonationBanner />

            <div className="flex min-h-dvh flex-col bg-muted/40 lg:flex-row">
                <aside
                    className={cn(
                        'hidden shrink-0 flex-col transition-[width] duration-200 lg:sticky lg:top-0 lg:flex lg:h-dvh',
                        collapsed ? 'w-16' : 'w-64',
                    )}
                >
                    <div
                        className={cn('flex h-14 items-center px-3', collapsed ? 'justify-center' : 'justify-between')}
                    >
                        {!collapsed && (
                            <Link href="/dashboard" className="flex items-center gap-2.5 px-1 font-semibold" prefetch>
                                <span className="flex size-7 items-center justify-center rounded-md bg-primary text-xs font-semibold text-primary-foreground">
                                    {name.charAt(0)}
                                </span>
                                <span className="truncate text-sm">{name}</span>
                            </Link>
                        )}

                        <Button
                            type="button"
                            variant="ghost"
                            size="icon"
                            className="size-8 text-muted-foreground"
                            onClick={() => setCollapsed((prev) => !prev)}
                            aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
                        >
                            {collapsed ? <PanelLeftOpen className="size-4" /> : <PanelLeftClose className="size-4" />}
                        </Button>
                    </div>

                    <nav className="flex flex-col gap-1 px-2.5 py-2">
                        {primaryNav.map((item) => {
                            const Icon = item.icon;
                            const active = isActive(item.href, item.matchPrefixes);

                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    prefetch
                                    title={collapsed ? item.label : undefined}
                                    className={cn(
                                        'flex items-center gap-2.5 rounded-md px-2.5 py-2 text-sm font-medium transition-colors',
                                        collapsed && 'justify-center px-0',
                                        active
                                            ? 'bg-background text-foreground shadow-xs'
                                            : 'text-muted-foreground hover:bg-background/60 hover:text-foreground',
                                    )}
                                >
                                    <Icon className="size-4 shrink-0" />
                                    {!collapsed && <span className="truncate">{item.label}</span>}
                                </Link>
                            );
                        })}
                    </nav>

                    <div className="flex-1" />

                    <nav className="flex flex-col gap-1 px-2.5 py-2">
                        {externalNav.map((item) => {
                            const Icon = item.icon;

                            return (
                                <a
                                    key={item.href}
                                    href={item.href}
                                    target="_blank"
                                    rel="noreferrer"
                                    title={collapsed ? item.label : undefined}
                                    className={cn(
                                        'flex items-center gap-2.5 rounded-md px-2.5 py-2 text-sm font-medium text-muted-foreground transition-colors hover:bg-background/60 hover:text-foreground',
                                        collapsed && 'justify-center px-0',
                                    )}
                                >
                                    <Icon className="size-4 shrink-0" />
                                    {!collapsed && <span className="truncate">{item.label}</span>}
                                </a>
                            );
                        })}
                    </nav>

                    {user && (
                        <div className={cn('flex items-center gap-1 p-2.5', collapsed && 'flex-col')}>
                            <div className="min-w-0 flex-1">
                                <DropdownMenu>
                                    <DropdownMenuTrigger asChild>
                                        <Button
                                            variant="ghost"
                                            className={cn(
                                                'h-auto w-full justify-between px-2 py-2',
                                                collapsed && 'justify-center px-0',
                                            )}
                                        >
                                            <span className="flex min-w-0 items-center gap-2.5">
                                                <span className="flex size-7 shrink-0 items-center justify-center rounded-md bg-primary text-xs font-semibold text-primary-foreground">
                                                    {initials}
                                                </span>
                                                {!collapsed && (
                                                    <span className="truncate text-sm font-medium">{user.name}</span>
                                                )}
                                            </span>
                                            {!collapsed && (
                                                <ChevronsUpDown className="size-4 shrink-0 text-muted-foreground" />
                                            )}
                                        </Button>
                                    </DropdownMenuTrigger>
                                    <UserMenuContent user={user} side="top" align="start" />
                                </DropdownMenu>
                            </div>
                            <AppearanceToggle align="start" />
                        </div>
                    )}
                </aside>

                <header className="sticky top-0 z-30 flex h-14 items-center justify-between border-b bg-background px-4 lg:hidden">
                    <div className="flex items-center gap-2">
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon"
                            onClick={() => setMobileOpen((open) => !open)}
                            aria-label="Toggle navigation"
                        >
                            {mobileOpen ? <X className="size-5" /> : <Menu className="size-5" />}
                        </Button>
                        <Link href="/dashboard" className="flex items-center gap-2 font-semibold" prefetch>
                            <span className="flex size-6 items-center justify-center rounded-md bg-primary text-xs text-primary-foreground">
                                {name.charAt(0)}
                            </span>
                            <span className="text-sm">{name}</span>
                        </Link>
                    </div>

                    <div className="flex items-center gap-1">
                        <AppearanceToggle />
                        {user && (
                            <DropdownMenu>
                                <DropdownMenuTrigger asChild>
                                    <Button variant="ghost" className="gap-2 px-2">
                                        <span className="flex size-7 items-center justify-center rounded-md bg-primary text-xs font-semibold text-primary-foreground">
                                            {initials}
                                        </span>
                                        <span className="hidden text-sm font-medium sm:inline">{user.name}</span>
                                    </Button>
                                </DropdownMenuTrigger>
                                <UserMenuContent user={user} side="bottom" align="end" />
                            </DropdownMenu>
                        )}
                    </div>
                </header>

                {mobileOpen && (
                    <div className="border-b bg-background px-4 py-3 lg:hidden">
                        <nav className="flex flex-col gap-1">
                            {primaryNav.map((item) => {
                                const Icon = item.icon;
                                const active = isActive(item.href, item.matchPrefixes);

                                return (
                                    <Link
                                        key={item.href}
                                        href={item.href}
                                        prefetch
                                        onClick={() => setMobileOpen(false)}
                                        className={cn(
                                            'flex items-center gap-2.5 rounded-md px-3 py-2 text-sm font-medium transition-colors',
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

                <main className="min-w-0 flex-1 lg:p-2 lg:ps-0">
                    <div className="min-h-full bg-background p-6 lg:rounded-xl lg:border lg:p-8 lg:shadow-xs">
                        {children}
                    </div>
                </main>
            </div>
        </>
    );
}

function UserMenuContent({ user, side, align }: { user: User; side: 'top' | 'bottom'; align: 'start' | 'end' }) {
    return (
        <DropdownMenuContent side={side} align={align} className="w-56">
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
    );
}
