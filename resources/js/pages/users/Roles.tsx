import { router, usePage } from '@inertiajs/react';
import { Check, Search, X } from 'lucide-react';
import { useState } from 'react';

import { Alert, AlertDescription } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Combobox } from '@/components/ui/combobox';
import { Input } from '@/components/ui/input';
import { Separator } from '@/components/ui/separator';
import AppLayout from '@/layouts/AppLayout';

interface RoleOption {
    id: number;
    name: string;
    description: string | null;
}

interface UserWithRoles {
    id: number;
    name: string;
    email: string;
    roles: RoleOption[];
}

interface Props {
    users: UserWithRoles[];
    roles: RoleOption[];
}

export default function UserRoles({ users, roles }: Props) {
    const { status } = usePage().props;
    const [search, setSearch] = useState('');
    const [pendingRoles, setPendingRoles] = useState<Record<number, number[]>>({});
    const [savingUserId, setSavingUserId] = useState<number | null>(null);

    const filteredUsers = users.filter((user) => {
        const term = search.trim().toLowerCase();
        if (!term) return true;
        return user.name.toLowerCase().includes(term) || user.email.toLowerCase().includes(term);
    });

    function getUserRoleIds(user: UserWithRoles): number[] {
        return pendingRoles[user.id] ?? user.roles.map((role) => role.id);
    }

    function setUserRoleIds(userId: number, roleIds: number[]) {
        setPendingRoles((prev) => ({ ...prev, [userId]: roleIds }));
    }

    function addRole(user: UserWithRoles, roleId: number) {
        const current = getUserRoleIds(user);
        if (!current.includes(roleId)) {
            setUserRoleIds(user.id, [...current, roleId]);
        }
    }

    function removeRole(user: UserWithRoles, roleId: number) {
        const current = getUserRoleIds(user);
        setUserRoleIds(
            user.id,
            current.filter((id) => id !== roleId),
        );
    }

    function hasChanges(user: UserWithRoles): boolean {
        const current = [...getUserRoleIds(user)].sort((a, b) => a - b);
        const original = user.roles.map((role) => role.id).sort((a, b) => a - b);
        return current.length !== original.length || current.some((id, index) => id !== original[index]);
    }

    function saveUserRoles(user: UserWithRoles) {
        setSavingUserId(user.id);
        router.put(
            `/users/${user.id}/roles`,
            { role_ids: getUserRoleIds(user) },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setPendingRoles((prev) => {
                        const next = { ...prev };
                        delete next[user.id];
                        return next;
                    });
                },
                onFinish: () => setSavingUserId(null),
            },
        );
    }

    function createRoleInline(name: string) {
        return new Promise<void>((resolve) => {
            router.post(
                '/roles',
                { name },
                {
                    preserveScroll: true,
                    onFinish: () => resolve(),
                },
            );
        });
    }

    return (
        <AppLayout title="User Roles">
            <div className="flex flex-col gap-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">User Roles</h1>
                        <p className="mt-1 text-sm text-muted-foreground">
                            Assign one or more roles to each user account.
                        </p>
                    </div>

                    <div className="relative w-full sm:w-72">
                        <Search className="pointer-events-none absolute top-2.5 left-3 size-4 text-muted-foreground" />
                        <Input
                            value={search}
                            onChange={(event) => setSearch(event.target.value)}
                            placeholder="Search users by name or email..."
                            className="pl-9"
                        />
                    </div>
                </div>

                {status && (
                    <Alert variant="success">
                        <AlertDescription>{status}</AlertDescription>
                    </Alert>
                )}

                <Separator />

                <div className="grid gap-4 md:grid-cols-2">
                    {filteredUsers.map((user) => {
                        const assignedIds = getUserRoleIds(user);
                        const assignedRoles = roles.filter((role) => assignedIds.includes(role.id));
                        const availableOptions = roles
                            .filter((role) => !assignedIds.includes(role.id))
                            .map((role) => ({ value: String(role.id), label: role.name }));
                        const dirty = hasChanges(user);

                        return (
                            <Card key={user.id} className="flex flex-col">
                                <CardHeader>
                                    <CardTitle className="text-base">{user.name}</CardTitle>
                                    <CardDescription className="truncate">{user.email}</CardDescription>
                                </CardHeader>
                                <CardContent className="flex flex-1 flex-col gap-4">
                                    <div className="flex flex-wrap gap-1.5">
                                        {assignedRoles.length > 0 ? (
                                            assignedRoles.map((role) => (
                                                <Badge key={role.id} variant="secondary" className="gap-1 pr-1">
                                                    <span>{role.name}</span>
                                                    <button
                                                        type="button"
                                                        onClick={() => removeRole(user, role.id)}
                                                        className="rounded-xs p-0.5 hover:bg-foreground/10"
                                                        aria-label={`Remove ${role.name}`}
                                                    >
                                                        <X className="size-3" />
                                                    </button>
                                                </Badge>
                                            ))
                                        ) : (
                                            <span className="text-xs text-muted-foreground">No roles assigned.</span>
                                        )}
                                    </div>

                                    <div className="mt-auto flex flex-col gap-3 pt-2">
                                        <Combobox
                                            value=""
                                            options={availableOptions}
                                            placeholder="Assign or create role..."
                                            searchPlaceholder="Search roles..."
                                            onValueChange={(value) => {
                                                const id = Number(value);
                                                if (id) {
                                                    addRole(user, id);
                                                }
                                            }}
                                            onCreate={createRoleInline}
                                            createLabel={(query) => `Create role "${query.toLowerCase()}"`}
                                        />

                                        {dirty && (
                                            <div className="flex items-center justify-end gap-2">
                                                <Button
                                                    type="button"
                                                    variant="outline"
                                                    size="sm"
                                                    onClick={() =>
                                                        setPendingRoles((prev) => {
                                                            const next = { ...prev };
                                                            delete next[user.id];
                                                            return next;
                                                        })
                                                    }
                                                >
                                                    Reset
                                                </Button>
                                                <Button
                                                    type="button"
                                                    size="sm"
                                                    disabled={savingUserId === user.id}
                                                    onClick={() => saveUserRoles(user)}
                                                >
                                                    <Check />
                                                    {savingUserId === user.id ? 'Saving...' : 'Save roles'}
                                                </Button>
                                            </div>
                                        )}
                                    </div>
                                </CardContent>
                            </Card>
                        );
                    })}
                </div>
            </div>
        </AppLayout>
    );
}
