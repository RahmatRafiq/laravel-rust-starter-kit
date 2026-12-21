import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { AppearanceToggle } from '@/components/AppearanceToggle';
import { AppLogo } from '@/components/AppLogo';
import { ImpersonationBanner } from '@/components/ImpersonationBanner';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';

interface AuthLayoutProps {
    title: string;
    description: string;
    children: ReactNode;
}

export default function AuthLayout({ title, description, children }: AuthLayoutProps) {
    return (
        <>
            <Head title={title} />

            <ImpersonationBanner />

            <div className="relative flex min-h-svh flex-col items-center justify-center gap-6 bg-muted/40 p-6 md:p-10">
                <div className="absolute top-4 right-4">
                    <AppearanceToggle />
                </div>

                <div className="flex w-full max-w-sm flex-col gap-6">
                    <Link href="/" className="flex items-center justify-center self-center" prefetch>
                        <AppLogo />
                    </Link>

                    <Card>
                        <CardHeader className="text-center">
                            <CardTitle className="text-xl">{title}</CardTitle>
                            <CardDescription>{description}</CardDescription>
                        </CardHeader>
                        <CardContent>{children}</CardContent>
                    </Card>
                </div>
            </div>
        </>
    );
}
