import { router } from '@inertiajs/react';
import { Check, X } from 'lucide-react';
import { useCallback, useMemo, useState } from 'react';
import { toast } from 'sonner';

import { DetailGrid } from '@/components/DetailGrid';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Combobox } from '@/components/ui/combobox';
import { DataTable, type DataTableColumnDef } from '@/components/ui/data-table';
import { Separator } from '@/components/ui/separator';
import AppLayout from '@/layouts/AppLayout';
import { inlineCreate } from '@/lib/inline-create';
import type { Paginator, RoleOption, TableQuery, UserWithRoles } from '@/types';

interface Props {
    users: Paginator<UserWithRoles>;
    roles: RoleOption[];
    table: TableQuery;
}

export default function UserRoles({ users, roles, table }: Props) {
    const [pendingRoles, setPendingRoles] = useState<Record<number, number[]>>({});
    const [savingUserId, setSavingUserId] = useState<number | null>(null);

    const getUserRoleIds = useCallback(
        (user: UserWithRoles): number[] => pendingRoles[user.id] ?? user.roles.map((role) => role.id),
        [pendingRoles],
    );

    const addRole = useCallback(
        (user: UserWithRoles, roleId: number) => {
            const current = getUserRoleIds(user);
            if (!current.includes(roleId)) {
                setPendingRoles((prev) => ({ ...prev, [user.id]: [...current, roleId] }));
            }
        },
        [getUserRoleIds],
    );

    const removeRole = useCallback(
        (user: UserWithRoles, roleId: number) => {
            const current = getUserRoleIds(user);
            setPendingRoles((prev) => ({
                ...prev,
                [user.id]: current.filter((id) => id !== roleId),
            }));
        },
        [getUserRoleIds],
    );

    const hasChanges = useCallback(
        (user: UserWithRoles): boolean => {
            const current = [...getUserRoleIds(user)].sort((a, b) => a - b);
            const original = user.roles.map((role) => role.id).sort((a, b) => a - b);
            return current.length !== original.length || current.some((id, index) => id !== original[index]);
        },
        [getUserRoleIds],
    );

    const saveUserRoles = useCallback(
        (user: UserWithRoles) => {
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
                    onError: (errors) => {
                        toast.error(errors.role_ids ?? 'Failed to update user roles.');
                    },
                    onFinish: () => setSavingUserId(null),
                },
            );
        },
        [getUserRoleIds],
    );

    const createRoleInline = useCallback((name: string) => {
        return inlineCreate('/roles', { name, inline: true });
    }, []);

    const columns = useMemo<DataTableColumnDef<UserWithRoles>[]>(
        () => [
            {
                accessorKey: 'name',
                header: 'User',
                cell: ({ row }) => <span className="font-medium">{row.original.name}</span>,
            },
            {
                accessorKey: 'email',
                header: 'Email',
                cell: ({ row }) => <span className="text-muted-foreground">{row.original.email}</span>,
            },
            {
                id: 'roles',
                accessorFn: (row) => row.roles.map((role) => role.name).join(', '),
                header: 'Roles',
                enableSorting: false,
                cell: ({ row }) => {
                    const user = row.original;
                    const assignedIds = getUserRoleIds(user);
                    const assignedRoles = roles.filter((role) => assignedIds.includes(role.id));
                    const availableOptions = roles
                        .filter((role) => !assignedIds.includes(role.id))
                        .map((role) => ({ value: String(role.id), label: role.name }));

                    return (
                        <div className="flex flex-col gap-2 py-0.5">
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
                                    <span className="text-xs text-muted-foreground">No roles assigned</span>
                                )}
                            </div>

                            <div className="w-60">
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
                            </div>
                        </div>
                    );
                },
            },
            {
                id: 'actions',
                header: '',
                enableHiding: false,
                enableSorting: false,
                enableGlobalFilter: false,
                cell: ({ row }) => {
                    const user = row.original;
                    const dirty = hasChanges(user);

                    if (!dirty) {
                        return <span className="text-xs text-muted-foreground">Synced</span>;
                    }

                    return (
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
                                {savingUserId === user.id ? 'Saving...' : 'Save'}
                            </Button>
                        </div>
                    );
                },
            },
        ],
        [addRole, createRoleInline, getUserRoleIds, hasChanges, removeRole, roles, saveUserRoles, savingUserId],
    );

    return (
        <AppLayout title="User Roles">
            <div className="flex flex-col gap-6">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">User Roles</h1>
                    <p className="mt-1 text-sm text-muted-foreground">
                        Search users, sort columns, and assign one or more roles inline.
                    </p>
                </div>

                <Separator />

                <DataTable
                    data={users.data}
                    server={{ paginator: users, query: table }}
                    columns={columns}
                    searchPlaceholder="Search users by name, email, or role..."
                    emptyText="No users found."
                    renderSubComponent={(user) => (
                        <div className="flex flex-col gap-2 text-sm">
                            <p className="font-medium text-foreground">Role details for {user.name}</p>
                            {user.roles.length > 0 ? (
                                <DetailGrid
                                    items={user.roles.map((role) => ({
                                        key: role.id,
                                        title: role.name,
                                        titleClassName: 'capitalize',
                                        subtitle: role.description ?? 'No description',
                                    }))}
                                />
                            ) : (
                                <p className="text-xs text-muted-foreground">
                                    This user currently has no assigned roles.
                                </p>
                            )}
                        </div>
                    )}
                />
            </div>
        </AppLayout>
    );
}
