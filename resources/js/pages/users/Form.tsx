import { Link, useForm } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import type { FormEvent } from 'react';

import { InputError } from '@/components/InputError';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AppLayout from '@/layouts/AppLayout';
import type { UserFormData } from '@/types';

interface Props {
    user: UserFormData | null;
}

export default function UserForm({ user }: Props) {
    const isEditing = user !== null;
    const form = useForm({ name: user?.name ?? '', email: user?.email ?? '', verified: false });

    function submitForm(event: FormEvent) {
        event.preventDefault();

        if (isEditing) {
            form.patch(`/users/${user.id}`);
            return;
        }

        form.post('/users');
    }

    return (
        <AppLayout title={isEditing ? 'Edit user' : 'Create user'}>
            <div className="flex flex-col gap-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">
                            {isEditing ? `Edit user: ${user.name}` : 'Create user'}
                        </h1>
                        <p className="mt-1 text-sm text-muted-foreground">
                            {isEditing
                                ? 'Changing the email address marks it unverified.'
                                : 'The new user receives a link to set their own password.'}
                        </p>
                    </div>
                    <Button asChild variant="outline" size="sm">
                        <Link href="/users">
                            <ArrowLeft />
                            Back to users
                        </Link>
                    </Button>
                </div>

                <Card>
                    <CardHeader>
                        <CardTitle>{isEditing ? 'Account details' : 'New user'}</CardTitle>
                        <CardDescription>
                            {isEditing
                                ? 'Update the name and email address for this account.'
                                : 'The user receives an email with a link to choose their own password.'}
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submitForm} className="flex max-w-md flex-col gap-4">
                            <div className="grid gap-2">
                                <Label htmlFor="user-name">Name</Label>
                                <Input
                                    id="user-name"
                                    value={form.data.name}
                                    onChange={(event) => form.setData('name', event.target.value)}
                                    placeholder="Full name"
                                    required
                                    aria-invalid={Boolean(form.errors.name)}
                                />
                                <InputError message={form.errors.name} />
                            </div>

                            <div className="grid gap-2">
                                <Label htmlFor="user-email">Email</Label>
                                <Input
                                    id="user-email"
                                    type="email"
                                    value={form.data.email}
                                    onChange={(event) => form.setData('email', event.target.value)}
                                    placeholder="name@example.com"
                                    required
                                    aria-invalid={Boolean(form.errors.email)}
                                />
                                <InputError message={form.errors.email} />
                            </div>

                            {!isEditing && (
                                <label className="flex items-center gap-2 text-sm select-none">
                                    <input
                                        type="checkbox"
                                        checked={form.data.verified}
                                        onChange={(event) => form.setData('verified', event.target.checked)}
                                        className="size-4 rounded border border-input accent-primary"
                                    />
                                    <span>Mark email as verified</span>
                                </label>
                            )}

                            <div className="flex items-center gap-2">
                                <Button type="submit" disabled={form.processing}>
                                    {form.processing ? 'Saving...' : isEditing ? 'Update user' : 'Create user'}
                                </Button>
                                <Button asChild type="button" variant="outline">
                                    <Link href="/users">Cancel</Link>
                                </Button>
                            </div>
                        </form>
                    </CardContent>
                </Card>
            </div>
        </AppLayout>
    );
}
