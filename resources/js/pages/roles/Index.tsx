import { router, useForm, usePage } from '@inertiajs/react';
import { Pencil, Plus, Shield, Trash2, X } from 'lucide-react';
import { type FormEvent, useState } from 'react';

import { InputError } from '@/components/InputError';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Combobox } from '@/components/ui/combobox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Separator } from '@/components/ui/separator';
import AppLayout from '@/layouts/AppLayout';

interface PermissionItem {
    id: number;
    name: string;
    description: string | null;
}

interface RoleItem {
    id: number;
    name: string;
    description: string | null;
    users_count: number;
    permissions: PermissionItem[];
}

interface Props {
    roles: RoleItem[];
    permissions: PermissionItem[];
}

export default function RolesIndex({ roles, permissions }: Props) {
    const { auth, status } = usePage().props;
    const canManage = auth.permissions?.roles.manage ?? false;

    const [editingRole, setEditingRole] = useState<RoleItem | null>(null);
    const [showCreateForm, setShowCreateForm] = useState(false);

    const form = useForm({
        name: '',
        description: '',
        permission_ids: [] as number[],
    });

    function startCreate() {
        setEditingRole(null);
        form.setData({ name: '', description: '', permission_ids: [] });
        form.clearErrors();
        setShowCreateForm(true);
    }

    function startEdit(role: RoleItem) {
        setShowCreateForm(false);
        setEditingRole(role);
        form.setData({
            name: role.name,
            description: role.description ?? '',
            permission_ids: role.permissions.map((permission) => permission.id),
        });
        form.clearErrors();
    }

    function cancelForm() {
        setShowCreateForm(false);
        setEditingRole(null);
        form.reset();
        form.clearErrors();
    }

    function togglePermission(permissionId: number) {
        const exists = form.data.permission_ids.includes(permissionId);
        const nextIds = exists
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

        if (editingRole) {
            form.patch(`/roles/${editingRole.id}`, {
                preserveScroll: true,
                onSuccess: () => cancelForm(),
            });
            return;
        }

        form.post('/roles', {
            preserveScroll: true,
            onSuccess: () => cancelForm(),
        });
    }

    function deleteRole(role: RoleItem) {
        router.delete(`/roles/${role.id}`, {
            preserveScroll: true,
        });
    }

    const availablePermissionOptions = permissions
        .filter((permission) => !form.data.permission_ids.includes(permission.id))
        .map((permission) => ({
            value: String(permission.id),
            label: permission.name,
        }));

    return (
        <AppLayout title="Roles & Permissions">
            <div className="flex flex-col gap-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">Roles &amp; Permissions</h1>
                        <p className="mt-1 text-sm text-muted-foreground">
                            Manage application roles and assign fine-grained permissions.
                        </p>
                    </div>

                    {canManage && !showCreateForm && !editingRole && (
                        <Button type="button" onClick={startCreate}>
                            <Plus />
                            New role
                        </Button>
                    )}
                </div>

                {status && (
                    <Alert variant="success">
                        <AlertDescription>{status}</AlertDescription>
                    </Alert>
                )}

                <Separator />

                {(showCreateForm || editingRole) && canManage && (
                    <Card>
                        <CardHeader className="flex flex-row items-start justify-between gap-4">
                            <div>
                                <CardTitle>{editingRole ? `Edit role: ${editingRole.name}` : 'Create role'}</CardTitle>
                                <CardDescription>
                                    Define the role name and attach permissions (you can also create permissions
                                    inline).
                                </CardDescription>
                            </div>
                            <Button type="button" variant="ghost" size="icon" onClick={cancelForm} aria-label="Close">
                                <X className="size-4" />
                            </Button>
                        </CardHeader>
                        <CardContent>
                            <form onSubmit={submitForm} className="flex flex-col gap-4 max-w-2xl">
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <div className="grid gap-2">
                                        <Label htmlFor="role-name">Role name</Label>
                                        <Input
                                            id="role-name"
                                            value={form.data.name}
                                            onChange={(event) => form.setData('name', event.target.value)}
                                            readOnly={editingRole?.name === 'admin'}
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
                                        {form.processing ? 'Saving...' : editingRole ? 'Update role' : 'Create role'}
                                    </Button>
                                    <Button type="button" variant="outline" onClick={cancelForm}>
                                        Cancel
                                    </Button>
                                </div>
                            </form>
                        </CardContent>
                    </Card>
                )}

                <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
                    {roles.map((role) => (
                        <Card key={role.id} className="flex flex-col">
                            <CardHeader>
                                <div className="flex items-start justify-between gap-2">
                                    <div className="flex items-center gap-2">
                                        <Shield className="size-4 text-muted-foreground" />
                                        <CardTitle className="text-base capitalize">{role.name}</CardTitle>
                                    </div>
                                    <Badge variant="secondary">
                                        {role.users_count} {role.users_count === 1 ? 'user' : 'users'}
                                    </Badge>
                                </div>
                                <CardDescription>{role.description ?? 'No description provided.'}</CardDescription>
                            </CardHeader>
                            <CardContent className="flex flex-1 flex-col gap-4">
                                <div className="flex flex-1 flex-wrap content-start gap-1.5">
                                    {role.permissions.length > 0 ? (
                                        role.permissions.map((permission) => (
                                            <Badge key={permission.id} variant="outline">
                                                {permission.name}
                                            </Badge>
                                        ))
                                    ) : (
                                        <span className="text-xs text-muted-foreground">No permissions assigned.</span>
                                    )}
                                </div>

                                {canManage && (
                                    <div className="flex items-center gap-2 border-t pt-3">
                                        <Button
                                            type="button"
                                            variant="outline"
                                            size="sm"
                                            onClick={() => startEdit(role)}
                                        >
                                            <Pencil />
                                            Edit
                                        </Button>

                                        {role.name !== 'admin' && (
                                            <Button
                                                type="button"
                                                variant="ghost"
                                                size="sm"
                                                className="text-destructive hover:text-destructive"
                                                onClick={() => deleteRole(role)}
                                            >
                                                <Trash2 />
                                                Delete
                                            </Button>
                                        )}
                                    </div>
                                )}
                            </CardContent>
                        </Card>
                    ))}
                </div>
            </div>
        </AppLayout>
    );
}
