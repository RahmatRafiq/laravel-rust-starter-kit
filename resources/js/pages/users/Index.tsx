import { Link, router } from '@inertiajs/react';
import { Pencil, Plus, Trash2 } from 'lucide-react';
import { useMemo, useState } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { DataTable, type DataTableColumnDef } from '@/components/ui/data-table';
import UsersLayout from '@/layouts/UsersLayout';
import type { Paginator, TableQuery, UserRow } from '@/types';

interface Props {
    users: Paginator<UserRow>;
    table: TableQuery;
}

export default function UsersIndex({ users, table }: Props) {
    const [deletingUser, setDeletingUser] = useState<UserRow | null>(null);
    const [deleting, setDeleting] = useState(false);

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
                cell: ({ row }) => (
                    <div className="flex flex-wrap gap-1.5">
                        {row.original.roles.length > 0 ? (
                            row.original.roles.map((role) => (
                                <Badge key={role} variant="secondary" className="capitalize">
                                    {role}
                                </Badge>
                            ))
                        ) : (
                            <span className="text-xs text-muted-foreground">None</span>
                        )}
                    </div>
                ),
            },
            {
                accessorKey: 'created_at',
                header: 'Joined',
                cell: ({ row }) => <span className="text-muted-foreground">{row.original.created_at}</span>,
            },
            {
                id: 'actions',
                header: '',
                enableHiding: false,
                enableSorting: false,
                cell: ({ row }) => (
                    <div className="flex items-center justify-end gap-1">
                        {row.original.can.update && (
                            <Button asChild variant="ghost" size="sm">
                                <Link href={`/users/${row.original.id}/edit`} prefetch>
                                    <Pencil />
                                    Edit
                                </Link>
                            </Button>
                        )}
                        {row.original.can.delete && (
                            <Button
                                type="button"
                                variant="ghost"
                                size="sm"
                                className="text-destructive hover:text-destructive"
                                onClick={() => setDeletingUser(row.original)}
                            >
                                <Trash2 />
                                Delete
                            </Button>
                        )}
                    </div>
                ),
            },
        ],
        [],
    );

    return (
        <UsersLayout title="Users">
            <DataTable
                paginator={users}
                query={table}
                columns={columns}
                searchPlaceholder="Search users by name, email, or role..."
                emptyText="No users found."
                toolbar={
                    <Button asChild size="sm">
                        <Link href="/users/create" prefetch>
                            <Plus />
                            New user
                        </Link>
                    </Button>
                }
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
        </UsersLayout>
    );
}
