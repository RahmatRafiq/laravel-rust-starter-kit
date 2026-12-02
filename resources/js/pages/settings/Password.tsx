import { Form, usePage } from '@inertiajs/react';

import { InputError } from '@/components/InputError';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import SettingsLayout from '@/layouts/SettingsLayout';

export default function Password() {
    const { status } = usePage().props;

    return (
        <SettingsLayout title="Password settings">
            <div className="flex flex-col gap-6">
                {status && (
                    <Alert variant="success">
                        <AlertDescription>{status}</AlertDescription>
                    </Alert>
                )}

                <Card>
                    <CardHeader>
                        <CardTitle>Update password</CardTitle>
                        <CardDescription>
                            Ensure your account is using a long, random password to stay secure.
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Form
                            action="/settings/password"
                            method="put"
                            resetOnSuccess
                            resetOnError={['current_password', 'password', 'password_confirmation']}
                            className="flex flex-col gap-4"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-2">
                                        <Label htmlFor="current_password">Current password</Label>
                                        <Input
                                            id="current_password"
                                            name="current_password"
                                            type="password"
                                            required
                                            autoComplete="current-password"
                                            placeholder="Current password"
                                            aria-invalid={Boolean(errors.current_password)}
                                        />
                                        <InputError message={errors.current_password} />
                                    </div>

                                    <div className="grid gap-2">
                                        <Label htmlFor="password">New password</Label>
                                        <Input
                                            id="password"
                                            name="password"
                                            type="password"
                                            required
                                            autoComplete="new-password"
                                            placeholder="New password"
                                            aria-invalid={Boolean(errors.password)}
                                        />
                                        <InputError message={errors.password} />
                                    </div>

                                    <div className="grid gap-2">
                                        <Label htmlFor="password_confirmation">Confirm password</Label>
                                        <Input
                                            id="password_confirmation"
                                            name="password_confirmation"
                                            type="password"
                                            required
                                            autoComplete="new-password"
                                            placeholder="Confirm password"
                                            aria-invalid={Boolean(errors.password_confirmation)}
                                        />
                                        <InputError message={errors.password_confirmation} />
                                    </div>

                                    <div>
                                        <Button type="submit" disabled={processing}>
                                            {processing ? 'Saving...' : 'Save password'}
                                        </Button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </CardContent>
                </Card>
            </div>
        </SettingsLayout>
    );
}
