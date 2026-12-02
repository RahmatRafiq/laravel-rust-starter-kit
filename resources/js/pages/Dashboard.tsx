import { Link, usePage } from '@inertiajs/react';
import { ArrowRight, FileText, ShieldCheck, UserCheck, Users } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Separator } from '@/components/ui/separator';
import AppLayout from '@/layouts/AppLayout';

export default function Dashboard() {
    const { auth } = usePage().props;
    const user = auth.user;
    const roles = auth.roles ?? [];

    return (
        <AppLayout title="Dashboard">
            <div className="flex flex-col gap-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">
                            Welcome back{user ? `, ${user.name}` : ''}
                        </h1>
                        <p className="mt-1 text-sm text-muted-foreground">
                            You&apos;re logged in. Here are a few places to go next.
                        </p>
                    </div>

                    {roles.length > 0 && (
                        <div className="flex flex-wrap items-center gap-1.5">
                            {roles.map((role) => (
                                <Badge key={role} variant="secondary">
                                    {role}
                                </Badge>
                            ))}
                        </div>
                    )}
                </div>

                <Separator />

                <div className="grid gap-4 md:grid-cols-3">
                    <Card className="flex flex-col">
                        <CardHeader>
                            <div className="flex items-center gap-2 text-muted-foreground">
                                <FileText className="size-4" />
                                <CardDescription>CRUD Demo</CardDescription>
                            </div>
                            <CardTitle className="text-base">Posts &amp; Soft Deletes</CardTitle>
                        </CardHeader>
                        <CardContent className="flex flex-1 flex-col gap-4">
                            <p className="flex-1 text-sm text-muted-foreground">
                                Explore DataTable pagination, expandable row details, inline Combobox categories, and
                                Active / Trash / All tabs.
                            </p>
                            <div>
                                <Button asChild variant="outline" size="sm">
                                    <Link href="/posts" prefetch>
                                        Open Posts
                                        <ArrowRight />
                                    </Link>
                                </Button>
                            </div>
                        </CardContent>
                    </Card>

                    <Card className="flex flex-col">
                        <CardHeader>
                            <div className="flex items-center gap-2 text-muted-foreground">
                                <UserCheck className="size-4" />
                                <CardDescription>Account</CardDescription>
                            </div>
                            <CardTitle className="text-base">{user?.name}</CardTitle>
                        </CardHeader>
                        <CardContent className="flex flex-1 flex-col gap-4">
                            <p className="flex-1 truncate text-sm text-muted-foreground">{user?.email}</p>
                            <div>
                                <Button asChild variant="outline" size="sm">
                                    <Link href="/settings/profile" prefetch>
                                        Manage profile
                                        <ArrowRight />
                                    </Link>
                                </Button>
                            </div>
                        </CardContent>
                    </Card>

                    {auth.permissions?.roles.view || auth.permissions?.users.manage_roles ? (
                        <Card className="flex flex-col">
                            <CardHeader>
                                <div className="flex items-center gap-2 text-muted-foreground">
                                    <ShieldCheck className="size-4" />
                                    <CardDescription>Access Control</CardDescription>
                                </div>
                                <CardTitle className="text-base">Roles &amp; Permissions</CardTitle>
                            </CardHeader>
                            <CardContent className="flex flex-1 flex-col gap-4">
                                <p className="flex-1 text-sm text-muted-foreground">
                                    Manage roles, create permissions inline, and assign roles to users.
                                </p>
                                <div className="flex flex-wrap gap-2">
                                    {auth.permissions?.roles.view && (
                                        <Button asChild variant="outline" size="sm">
                                            <Link href="/roles" prefetch>
                                                Roles
                                                <ArrowRight />
                                            </Link>
                                        </Button>
                                    )}
                                    {auth.permissions?.users.manage_roles && (
                                        <Button asChild variant="outline" size="sm">
                                            <Link href="/users/roles" prefetch>
                                                <Users />
                                                Users
                                            </Link>
                                        </Button>
                                    )}
                                </div>
                            </CardContent>
                        </Card>
                    ) : (
                        <Card className="flex flex-col">
                            <CardHeader>
                                <div className="flex items-center gap-2 text-muted-foreground">
                                    <ShieldCheck className="size-4" />
                                    <CardDescription>Security</CardDescription>
                                </div>
                                <CardTitle className="text-base">Password &amp; Sessions</CardTitle>
                            </CardHeader>
                            <CardContent className="flex flex-1 flex-col gap-4">
                                <p className="flex-1 text-sm text-muted-foreground">
                                    Bcrypt hashing, encrypted sessions, CSRF protection, and Inertia history encryption
                                    are active.
                                </p>
                                <div>
                                    <Button asChild variant="outline" size="sm">
                                        <Link href="/settings/password" prefetch>
                                            Update password
                                            <ArrowRight />
                                        </Link>
                                    </Button>
                                </div>
                            </CardContent>
                        </Card>
                    )}
                </div>
            </div>
        </AppLayout>
    );
}
