import { Link, usePage } from '@inertiajs/react';
import { ChevronRight } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Landing } from '@/welcome/Landing';

interface Props {
    laravelVersion: string;
}

export default function Welcome({ laravelVersion }: Props) {
    const { auth } = usePage().props;

    return (
        <Landing
            version={laravelVersion}
            actions={
                auth.user ? (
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
                )
            }
            primaryAction={
                <Button asChild>
                    <Link href={auth.user ? '/dashboard' : '/register'} prefetch>
                        Get started
                        <ChevronRight />
                    </Link>
                </Button>
            }
        />
    );
}
