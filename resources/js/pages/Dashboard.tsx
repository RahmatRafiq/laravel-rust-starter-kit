import { Link, usePage } from '@inertiajs/react';
import { ArrowRight, KeyRound, ShieldCheck, UserCheck } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AppLayout from '@/layouts/AppLayout';

export default function Dashboard() {
    const { auth } = usePage().props;
    const user = auth.user;

    return (
        <AppLayout title="Dashboard">
            <div className="flex flex-col gap-6">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">Dashboard</h1>
                    <p className="text-sm text-muted-foreground">
                        Welcome back{user ? `, ${user.name}` : ''}. Your Laravel for Rust workspace is ready.
                    </p>
                </div>

                <div className="grid gap-4 md:grid-cols-3">
                    <Card>
                        <CardHeader>
                            <div className="flex items-center gap-2 text-muted-foreground">
                                <UserCheck className="size-4" />
                                <CardDescription>Signed in as</CardDescription>
                            </div>
                            <CardTitle className="text-base">{user?.name}</CardTitle>
                        </CardHeader>
                        <CardContent>
                            <p className="truncate text-sm text-muted-foreground">{user?.email}</p>
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <div className="flex items-center gap-2 text-muted-foreground">
                                <ShieldCheck className="size-4" />
                                <CardDescription>Session Security</CardDescription>
                            </div>
                            <CardTitle className="text-base">History Encrypted</CardTitle>
                        </CardHeader>
                        <CardContent>
                            <p className="text-sm text-muted-foreground">
                                Protected routes and encrypted Inertia history are active.
                            </p>
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <div className="flex items-center gap-2 text-muted-foreground">
                                <KeyRound className="size-4" />
                                <CardDescription>Account Settings</CardDescription>
                            </div>
                            <CardTitle className="text-base">Profile &amp; Password</CardTitle>
                        </CardHeader>
                        <CardContent>
                            <Button asChild variant="outline" size="sm">
                                <Link href="/settings/profile" prefetch>
                                    Manage account
                                    <ArrowRight />
                                </Link>
                            </Button>
                        </CardContent>
                    </Card>
                </div>
            </div>
        </AppLayout>
    );
}
