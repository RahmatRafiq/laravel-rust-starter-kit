import { Link, router } from '@inertiajs/react';
import { Check, Download, Pencil, Plus, Trash2, Upload, UserCheck, X } from 'lucide-react';
import { useCallback, useMemo, useState } from 'react';
import { toast } from 'sonner';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { CsvImportDialog } from '@/components/CsvImportDialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Combobox } from '@/components/ui/combobox';
import { DataTable, type DataTableColumnDef } from '@/components/ui/data-table';
import { Separator } from '@/components/ui/separator';
import AppLayout from '@/layouts/AppLayout';
import { inlineCreate } from '@/lib/inline-create';
import type { Paginator, TableQuery, UserRole, UserRow } from '@/types';
import { formatDate } from '@/lib/utils';

interface Props {
    users: Paginator<UserRow>;
    roles: UserRole[];
    table: TableQuery;
    can: {
        create: boolean;
        manage_roles: boolean;
        export: boolean;
    };
}

const USERS_SAMPLE_CSV = 'name,email,verified\nJane Doe,jane@example.com,true';

export default function UsersIndex({ users, roles, table, can }: Props) {
    const [deletingUser, setDeletingUser] = useState<UserRow | null>(null);
    const [deleting, setDeleting] = useState(false);
    const [impersonatingUser, setImpersonatingUser] = useState<UserRow | null>(null);
    const [impersonating, setImpersonating] = useState(false);
    const [importOpen, setImportOpen] = useState(false);
    const [pendingRoles, setPendingRoles] = useState<Record<number, number[]>>({});
    const [savingUserId, setSavingUserId] = useState<number | null>(null);

    function exportUsers() {
        const url = new URL(window.location.href);
        const params = new URLSearchParams();
        for (const key of ['search', 'sort', 'direction']) {
            const value = url.searchParams.get(key);
            if (value) {
                params.set(key, value);
            }
        }
        const query = params.toString();
        window.location.href = query ? `/users/export?${query}` : '/users/export';
    }

    function confirmDeleteUser() {
        if (!deletingUser) {
            return;
        }
        setDeleting(true);
        router.delete(`/users/${deletingUser.id}`, {
            preserveScroll: true,
            onFinish: () => {
                setDeleting(false);
                setDeletingUser(null);
            },
        });
    }

    function confirmImpersonateUser() {
        if (!impersonatingUser) {
            return;
        }
        setImpersonating(true);
        router.post(
            `/users/${impersonatingUser.id}/impersonate`,
            {},
            {
                onFinish: () => {
                    setImpersonating(false);
                    setImpersonatingUser(null);
                },
            },
        );
    }

    const roleIdsOf = useCallback(
        (user: UserRow): number[] => pendingRoles[user.id] ?? user.roles.map((role) => role.id),
        [pendingRoles],
    );

    const setRoleIds = useCallback((user: UserRow, roleIds: number[] | null) => {
        setPendingRoles((prev) => {
            const next = { ...prev };
            if (roleIds === null) {
                delete next[user.id];
            } else {
                next[user.id] = roleIds;
            }
            return next;
        });
    }, []);

    const isDirty = useCallback(
        (user: UserRow): boolean => {
            const current = [...roleIdsOf(user)].sort((a, b) => a - b);
            const original = user.roles.map((role) => role.id).sort((a, b) => a - b);
            return current.length !== original.length || current.some((id, index) => id !== original[index]);
        },
        [roleIdsOf],
    );

    const saveRoles = useCallback(
        (user: UserRow) => {
            setSavingUserId(user.id);
            router.put(
                `/users/${user.id}/roles`,
                { role_ids: roleIdsOf(user) },
                {
                    preserveScroll: true,
                    onSuccess: () => setRoleIds(user, null),
                    onError: (errors) => {
                        toast.error(errors.role_ids ?? 'Failed to update user roles.');
                    },
                    onFinish: () => setSavingUserId(null),
                },
            );
        },
        [roleIdsOf, setRoleIds],
    );

    const columns = useMemo<DataTableColumnDef<UserRow>[]>(
        () => [
            {
                accessorKey: 'name',
                header: 'Name',
                cell: ({ row }) => <span className="font-medium text-foreground">{row.original.name}</span>,
            },
            {
                accessorKey: 'email',
                header: 'Email',
                cell: ({ row }) => (
                    <div className="flex items-center gap-2">
                        <span className="text-muted-foreground">{row.original.email}</span>
                        {!row.original.email_verified_at && <Badge variant="outline">Unverified</Badge>}
                    </div>
                ),
            },
            {
                id: 'roles',
                header: 'Roles',
                enableSorting: false,
                cell: ({ row }) => {
                    const user = row.original;
                    const assignedIds = roleIdsOf(user);
                    const assigned = roles.filter((role) => assignedIds.includes(role.id));

                    return (
                        <div className="flex flex-col gap-2 py-0.5">
                            <div className="flex flex-wrap gap-1.5">
                                {assigned.length > 0 ? (
                                    assigned.map((role) => (
                                        <Badge key={role.id} variant="secondary" className="gap-1 capitalize">
                                            {role.name}
                                            {can.manage_roles && (
                                                <button
                                                    type="button"
                                                    onClick={() =>
                                                        setRoleIds(
                                                            user,
                                                            assignedIds.filter((id) => id !== role.id),
                                                        )
                                                    }
                                                    className="rounded-xs p-0.5 hover:bg-foreground/10"
                                                    aria-label={`Remove ${role.name}`}
                                                >
                                                    <X className="size-3" />
                                                </button>
                                            )}
                                        </Badge>
                                    ))
                                ) : (
                                    <span className="text-xs text-muted-foreground">None</span>
                                )}
                            </div>

                            {can.manage_roles && (
                                <div className="w-60">
                                    <Combobox
                                        value=""
                                        options={roles
                                            .filter((role) => !assignedIds.includes(role.id))
                                            .map((role) => ({ value: String(role.id), label: role.name }))}
                                        placeholder="Assign or create role..."
                                        searchPlaceholder="Search roles..."
                                        onValueChange={(value) => {
                                            const id = Number(value);
                                            if (id) {
                                                setRoleIds(user, [...assignedIds, id]);
                                            }
                                        }}
                                        onCreate={(name) => inlineCreate('/roles', { name, inline: true })}
                                        createLabel={(query) => `Create role "${query.toLowerCase()}"`}
                                    />
                                </div>
                            )}
                        </div>
                    );
                },
            },
            {
                accessorKey: 'created_at',
                header: 'Joined',
                cell: ({ row }) => <span className="text-muted-foreground">{formatDate(row.original.created_at)}</span>,
            },
            {
                id: 'actions',
                header: '',
                enableHiding: false,
                enableSorting: false,
                cell: ({ row }) => {
                    const user = row.original;

                    if (isDirty(user)) {
                        return (
                            <div className="flex items-center justify-end gap-2">
                                <Button
                                    type="button"
                                    variant="outline"
                                    size="sm"
                                    onClick={() => setRoleIds(user, null)}
                                >
                                    Reset
                                </Button>
                                <Button
                                    type="button"
                                    size="sm"
                                    disabled={savingUserId === user.id}
                                    onClick={() => saveRoles(user)}
                                >
                                    <Check />
                                    {savingUserId === user.id ? 'Saving...' : 'Save roles'}
                                </Button>
                            </div>
                        );
                    }

                    return (
                        <div className="flex items-center justify-end gap-1">
                            {user.can.impersonate && (
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="sm"
                                    onClick={() => setImpersonatingUser(user)}
                                >
                                    <UserCheck />
                                    Impersonate
                                </Button>
                            )}
                            {user.can.update && (
                                <Button asChild variant="ghost" size="sm">
                                    <Link href={`/users/${user.id}/edit`} prefetch>
                                        <Pencil />
                                        Edit
                                    </Link>
                                </Button>
                            )}
                            {user.can.delete && (
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="sm"
                                    className="text-destructive hover:text-destructive"
                                    onClick={() => setDeletingUser(user)}
                                >
                                    <Trash2 />
                                    Delete
                                </Button>
                            )}
                        </div>
                    );
                },
            },
        ],
        [can.manage_roles, isDirty, roleIdsOf, roles, saveRoles, savingUserId, setRoleIds],
    );

    return (
        <AppLayout title="Users">
            <div className="flex flex-col gap-6">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">Users</h1>
                    <p className="mt-1 text-sm text-muted-foreground">
                        Manage user accounts and the roles assigned to them.
                    </p>
                </div>

                <Separator />

                <DataTable
                    paginator={users}
                    query={table}
                    columns={columns}
                    searchPlaceholder="Search users by name, email, or role..."
                    emptyText="No users found."
                    toolbar={
                        <div className="flex flex-wrap items-center gap-2">
                            {can.export && (
                                <Button type="button" variant="outline" size="sm" onClick={exportUsers}>
                                    <Download />
                                    Export CSV
                                </Button>
                            )}
                            {can.create && (
                                <Button type="button" variant="outline" size="sm" onClick={() => setImportOpen(true)}>
                                    <Upload />
                                    Import CSV
                                </Button>
                            )}
                            {can.create && (
                                <Button asChild size="sm">
                                    <Link href="/users/create" prefetch>
                                        <Plus />
                                        New user
                                    </Link>
                                </Button>
                            )}
                        </div>
                    }
                />
            </div>

            <CsvImportDialog
                open={importOpen}
                onOpenChange={setImportOpen}
                title="Import users from CSV"
                description="Upload a CSV file containing user rows. Valid rows are imported and invalid rows are reported below."
                action="/users/import"
                sampleCsv={USERS_SAMPLE_CSV}
            />

            <ConfirmDialog
                open={deletingUser !== null}
                onOpenChange={(open) => {
                    if (!open) {
                        setDeletingUser(null);
                    }
                }}
                title="Delete user?"
                description={
                    deletingUser
                        ? `This will permanently delete ${deletingUser.name} (${deletingUser.email}) and all of their posts.`
                        : ''
                }
                confirmLabel="Delete user"
                processing={deleting}
                onConfirm={confirmDeleteUser}
            />

            <ConfirmDialog
                open={impersonatingUser !== null}
                onOpenChange={(open) => {
                    if (!open) {
                        setImpersonatingUser(null);
                    }
                }}
                title="Impersonate user?"
                description={
                    impersonatingUser
                        ? `You will switch into ${impersonatingUser.name} (${impersonatingUser.email})'s session. This action is recorded in Security Events.`
                        : ''
                }
                confirmLabel="Start impersonating"
                variant="default"
                processing={impersonating}
                onConfirm={confirmImpersonateUser}
            />
        </AppLayout>
    );
}
