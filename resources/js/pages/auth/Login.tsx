import { Form, Link, usePage } from '@inertiajs/react';

import { InputError } from '@/components/InputError';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AuthLayout from '@/layouts/AuthLayout';

export default function Login() {
    const { status } = usePage().props;

    return (
        <AuthLayout title="Log in to your account" description="Enter your email and password below to log in">
            {status && (
                <Alert variant="success" className="mb-4">
                    <AlertDescription>{status}</AlertDescription>
                </Alert>
            )}

            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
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

                        <div className="grid gap-2">
                            <div className="flex items-center justify-between">
                                <Label htmlFor="password">Password</Label>
                                <Link
                                    href="/forgot-password"
                                    className="text-xs text-muted-foreground underline underline-offset-4 hover:text-foreground"
                                    prefetch
                                >
                                    Forgot password?
                                </Link>
                            </div>
                            <Input
                                id="password"
                                name="password"
                                type="password"
                                required
                                autoComplete="current-password"
                                placeholder="Password"
                                aria-invalid={Boolean(errors.password)}
                            />
                            <InputError message={errors.password} />
                        </div>

                        <label className="flex items-center gap-2 text-sm select-none">
                            <input
                                type="checkbox"
                                name="remember"
                                className="size-4 rounded border border-input accent-primary"
                            />
                            <span>Remember me</span>
                        </label>

                        <Button type="submit" className="mt-1 w-full" disabled={processing}>
                            {processing ? 'Logging in...' : 'Log in'}
                        </Button>

                        <p className="text-center text-sm text-muted-foreground">
                            Don&apos;t have an account?{' '}
                            <Link href="/register" className="text-foreground underline underline-offset-4" prefetch>
                                Sign up
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
