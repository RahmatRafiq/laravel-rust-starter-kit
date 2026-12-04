import { Form, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import AuthLayout from '@/layouts/AuthLayout';

interface Props {
    email: string;
}

export default function VerifyEmail({ email }: Props) {
    return (
        <AuthLayout
            title="Verify your email"
            description={`Open the link we emailed to ${email} to verify your address.`}
        >
            <Form action="/verify-email" method="post" className="flex flex-col gap-4">
                {({ processing }) => (
                    <>
                        <Button type="submit" className="w-full" disabled={processing}>
                            {processing ? 'Sending link...' : 'Resend verification email'}
                        </Button>

                        <p className="text-center text-sm text-muted-foreground">
                            Wrong address?{' '}
                            <Link href="/settings/profile" className="text-foreground underline underline-offset-4">
                                Change it
                            </Link>{' '}
                            or{' '}
                            <Link
                                href="/logout"
                                method="post"
                                as="button"
                                className="text-foreground underline underline-offset-4"
                            >
                                log out
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
