import { Form, Link } from '@inertiajs/react';

import { InputError } from '@/components/InputError';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AuthLayout from '@/layouts/AuthLayout';

export default function ForgotPassword() {
    return (
        <AuthLayout title="Forgot password" description="Enter your email to receive a password reset link">
            <Form action="/forgot-password" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <div className="grid gap-2">
                            <Label htmlFor="email">Email address</Label>
                            <Input
                                id="email"
                                name="email"
                                type="email"
                                required
                                autoFocus
                                autoComplete="email"
                                placeholder="email@example.com"
                                aria-invalid={Boolean(errors.email)}
                            />
                            <InputError message={errors.email} />
                        </div>

                        <Button type="submit" className="mt-1 w-full" disabled={processing}>
                            {processing ? 'Sending link...' : 'Email password reset link'}
                        </Button>

                        <p className="text-center text-sm text-muted-foreground">
                            Or, return to{' '}
                            <Link href="/login" className="text-foreground underline underline-offset-4" prefetch>
                                log in
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
