import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { InputError } from '@/components/InputError';
import {
    AlertDialog,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import SettingsLayout from '@/layouts/SettingsLayout';

export default function Profile() {
    const { auth } = usePage().props;
    const user = auth.user;
    const [confirmingDelete, setConfirmingDelete] = useState(false);

    return (
        <SettingsLayout title="Profile settings">
            <div className="flex flex-col gap-6">
                <Card>
                    <CardHeader>
                        <CardTitle>Profile information</CardTitle>
                        <CardDescription>Update your name and email address.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Form action="/settings/profile" method="patch" className="flex flex-col gap-4">
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-2">
                                        <Label htmlFor="name">Name</Label>
                                        <Input
                                            id="name"
                                            name="name"
                                            type="text"
                                            defaultValue={user?.name ?? ''}
                                            required
                                            autoComplete="name"
                                            placeholder="Full name"
                                            aria-invalid={Boolean(errors.name)}
                                        />
                                        <InputError message={errors.name} />
                                    </div>

                                    <div className="grid gap-2">
                                        <Label htmlFor="email">Email address</Label>
                                        <Input
                                            id="email"
                                            name="email"
                                            type="email"
                                            defaultValue={user?.email ?? ''}
                                            required
                                            autoComplete="username"
                                            placeholder="Email address"
                                            aria-invalid={Boolean(errors.email)}
                                        />
                                        <InputError message={errors.email} />
                                        {user && !user.email_verified_at && (
                                            <p className="text-sm text-muted-foreground">
                                                Your email address is unverified.{' '}
                                                <Link
                                                    href="/verify-email"
                                                    method="post"
                                                    as="button"
                                                    className="text-foreground underline underline-offset-4"
                                                >
                                                    Resend the verification email.
                                                </Link>
                                            </p>
                                        )}
                                    </div>

                                    <div className="flex items-center gap-3">
                                        <Button type="submit" disabled={processing}>
                                            {processing ? 'Saving...' : 'Save'}
                                        </Button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </CardContent>
                </Card>

                <Card className="border-destructive/30">
                    <CardHeader>
                        <CardTitle className="text-destructive">Delete account</CardTitle>
                        <CardDescription>
                            Permanently delete your account and all associated session data.
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <AlertDialog open={confirmingDelete} onOpenChange={setConfirmingDelete}>
                            <AlertDialogTrigger asChild>
                                <Button type="button" variant="destructive">
                                    Delete account
                                </Button>
                            </AlertDialogTrigger>
                            <AlertDialogContent>
                                <AlertDialogHeader>
                                    <AlertDialogTitle>Are you sure you want to delete your account?</AlertDialogTitle>
                                    <AlertDialogDescription>
                                        Once your account is deleted, all associated session data will be permanently
                                        removed. Enter your password to confirm.
                                    </AlertDialogDescription>
                                </AlertDialogHeader>
                                <Form
                                    action="/settings/profile"
                                    method="delete"
                                    resetOnError={['password']}
                                    className="flex flex-col gap-4"
                                >
                                    {({ errors, processing }) => (
                                        <>
                                            <div className="grid gap-2">
                                                <Label htmlFor="delete_password">Confirm your current password</Label>
                                                <Input
                                                    id="delete_password"
                                                    name="password"
                                                    type="password"
                                                    required
                                                    autoFocus
                                                    autoComplete="current-password"
                                                    placeholder="Current password"
                                                    aria-invalid={Boolean(errors.password)}
                                                />
                                                <InputError message={errors.password} />
                                            </div>

                                            <AlertDialogFooter>
                                                <AlertDialogCancel disabled={processing}>Cancel</AlertDialogCancel>
                                                <Button type="submit" variant="destructive" disabled={processing}>
                                                    {processing ? 'Deleting...' : 'Confirm delete account'}
                                                </Button>
                                            </AlertDialogFooter>
                                        </>
                                    )}
                                </Form>
                            </AlertDialogContent>
                        </AlertDialog>
                    </CardContent>
                </Card>
            </div>
        </SettingsLayout>
    );
}
