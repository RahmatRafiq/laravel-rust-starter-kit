import { Link, router, useForm } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import { type FormEvent } from 'react';

import { InputError } from '@/components/InputError';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Combobox } from '@/components/ui/combobox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AppLayout from '@/layouts/AppLayout';
import type { PermissionItem, RoleFormData } from '@/types';

interface Props {
    role: RoleFormData | null;
    permissions: PermissionItem[];
}

export default function RoleForm({ role, permissions }: Props) {
    const isEditing = role !== null;
    const isAdminRole = role?.name === 'admin';

    const form = useForm({
        name: role?.name ?? '',
        description: role?.description ?? '',
        permission_ids: role?.permission_ids ?? [],
    });

    function togglePermission(permissionId: number) {
        const nextIds = form.data.permission_ids.includes(permissionId)
            ? form.data.permission_ids.filter((id) => id !== permissionId)
            : [...form.data.permission_ids, permissionId];
        form.setData('permission_ids', nextIds);
    }

    function handleCreatePermissionInline(name: string) {
        return new Promise<void>((resolve) => {
            router.post(
                '/permissions',
                { name },
                {
                    preserveScroll: true,
                    onFinish: () => resolve(),
                },
            );
        });
    }

    function submitForm(event: FormEvent) {
        event.preventDefault();

        if (isEditing) {
            form.patch(`/roles/${role.id}`);
            return;
        }

        form.post('/roles');
    }

    const availablePermissionOptions = permissions
        .filter((permission) => !form.data.permission_ids.includes(permission.id))
        .map((permission) => ({
            value: String(permission.id),
            label: permission.name,
        }));

    const pageTitle = isEditing ? `Edit role: ${role.name}` : 'Create role';

    return (
        <AppLayout title={isEditing ? 'Edit role' : 'Create role'}>
            <div className="flex flex-col gap-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">{pageTitle}</h1>
                        <p className="mt-1 text-sm text-muted-foreground">
                            Define the role name and attach permissions (you can also create permissions inline).
                        </p>
                    </div>
                    <Button asChild variant="outline" size="sm">
                        <Link href="/roles">
                            <ArrowLeft />
                            Back to roles
                        </Link>
                    </Button>
                </div>

                <Card>
                    <CardHeader>
                        <CardTitle>{isEditing ? 'Role details' : 'New role'}</CardTitle>
                        <CardDescription>
                            Configure role metadata and fine-grained permission assignments.
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submitForm} className="flex max-w-2xl flex-col gap-4">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <div className="grid gap-2">
                                    <Label htmlFor="role-name">Role name</Label>
                                    <Input
                                        id="role-name"
                                        value={form.data.name}
                                        onChange={(event) => form.setData('name', event.target.value)}
                                        readOnly={isAdminRole}
                                        placeholder="e.g. moderator"
                                        required
                                        aria-invalid={Boolean(form.errors.name)}
                                    />
                                    <InputError message={form.errors.name} />
                                </div>

                                <div className="grid gap-2">
                                    <Label htmlFor="role-description">Description</Label>
                                    <Input
                                        id="role-description"
                                        value={form.data.description}
                                        onChange={(event) => form.setData('description', event.target.value)}
                                        placeholder="Short description"
                                        aria-invalid={Boolean(form.errors.description)}
                                    />
                                    <InputError message={form.errors.description} />
                                </div>
                            </div>

                            <div className="grid gap-2">
                                <Label>Quick add or create permission inline</Label>
                                <Combobox
                                    value=""
                                    options={availablePermissionOptions}
                                    placeholder="Search or create a permission..."
                                    searchPlaceholder="Type permission name (e.g. posts.publish)..."
                                    onValueChange={(value) => {
                                        const id = Number(value);
                                        if (id && !form.data.permission_ids.includes(id)) {
                                            form.setData('permission_ids', [...form.data.permission_ids, id]);
                                        }
                                    }}
                                    onCreate={handleCreatePermissionInline}
                                    createLabel={(query) => `Create permission "${query.toLowerCase()}"`}
                                />
                            </div>

                            <div className="grid gap-2">
                                <Label>Assigned permissions</Label>
                                <div className="grid gap-2 sm:grid-cols-2 md:grid-cols-3">
                                    {permissions.map((permission) => {
                                        const checked = form.data.permission_ids.includes(permission.id);

                                        return (
                                            <label
                                                key={permission.id}
                                                className="flex cursor-pointer items-start gap-2.5 rounded-md border p-2.5 text-sm hover:bg-muted/50"
                                            >
                                                <input
                                                    type="checkbox"
                                                    checked={checked}
                                                    onChange={() => togglePermission(permission.id)}
                                                    className="mt-0.5 size-4 rounded border border-input accent-primary"
                                                />
                                                <div className="min-w-0">
                                                    <p className="truncate font-medium">{permission.name}</p>
                                                    {permission.description && (
                                                        <p className="truncate text-xs text-muted-foreground">
                                                            {permission.description}
                                                        </p>
                                                    )}
                                                </div>
                                            </label>
                                        );
                                    })}
                                </div>
                                <InputError message={form.errors.permission_ids} />
                            </div>

                            <div className="flex items-center gap-2">
                                <Button type="submit" disabled={form.processing}>
                                    {form.processing ? 'Saving...' : isEditing ? 'Update role' : 'Create role'}
                                </Button>
                                <Button asChild type="button" variant="outline">
                                    <Link href="/roles">Cancel</Link>
                                </Button>
                            </div>
                        </form>
                    </CardContent>
                </Card>
            </div>
        </AppLayout>
    );
}
