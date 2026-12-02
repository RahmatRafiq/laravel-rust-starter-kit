import { Link, router, usePage } from '@inertiajs/react';
import { Pencil, Plus, Shield, Trash2 } from 'lucide-react';
import { useMemo, useState } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { DataTable, type DataTableColumnDef } from '@/components/ui/data-table';
import { Separator } from '@/components/ui/separator';
import AppLayout from '@/layouts/AppLayout';
import type { RoleItem } from '@/types';

interface Props {
    roles: RoleItem[];
}

export default function RolesIndex({ roles }: Props) {
    const { auth } = usePage().props;
    const canManage = auth.permissions?.roles.manage ?? false;
    const [deletingRole, setDeletingRole] = useState<RoleItem | null>(null);
    const [deleting, setDeleting] = useState(false);

    function confirmDeleteRole() {
        if (!deletingRole) {
            return;
        }
        setDeleting(true);
        router.delete(`/roles/${deletingRole.id}`, {
            preserveScroll: true,
            onFinish: () => {
                setDeleting(false);
                setDeletingRole(null);
            },
        });
    }

    const columns = useMemo<DataTableColumnDef<RoleItem>[]>(
        () => [
            {
                accessorKey: 'name',
                header: 'Role',
                cell: ({ row }) => (
                    <div className="flex items-center gap-2 font-medium capitalize">
                        <Shield className="size-4 text-muted-foreground" />
                        <span>{row.original.name}</span>
                    </div>
                ),
            },
            {
                accessorKey: 'description',
                header: 'Description',
                cell: ({ row }) => (
                    <span className="text-muted-foreground">{row.original.description ?? 'No description'}</span>
                ),
            },
            {
                id: 'permissions',
                accessorFn: (row) => row.permissions.map((permission) => permission.name).join(', '),
                header: 'Permissions',
                enableSorting: false,
                cell: ({ row }) => (
                    <div className="flex flex-wrap gap-1.5">
                        {row.original.permissions.length > 0 ? (
                            row.original.permissions.map((permission) => (
                                <Badge key={permission.id} variant="outline">
                                    {permission.name}
                                </Badge>
                            ))
                        ) : (
                            <span className="text-xs text-muted-foreground">None</span>
                        )}
                    </div>
                ),
            },
            {
                accessorKey: 'users_count',
                header: 'Users',
                cell: ({ row }) => (
                    <Badge variant="secondary">
                        {row.original.users_count} {row.original.users_count === 1 ? 'user' : 'users'}
                    </Badge>
                ),
            },
            ...(canManage
                ? [
                      {
                          id: 'actions',
                          header: '',
                          enableHiding: false,
                          enableSorting: false,
                          enableGlobalFilter: false,
                          cell: ({ row }) => (
                              <div className="flex items-center justify-end gap-1">
                                  <Button asChild variant="ghost" size="sm">
                                      <Link href={`/roles/${row.original.id}/edit`}>
                                          <Pencil />
                                          Edit
                                      </Link>
                                  </Button>
                                  {row.original.name !== 'admin' && (
                                      <Button
                                          type="button"
                                          variant="ghost"
                                          size="sm"
                                          className="text-destructive hover:text-destructive"
                                          onClick={() => setDeletingRole(row.original)}
                                      >
                                          <Trash2 />
                                          Delete
                                      </Button>
                                  )}
                              </div>
                          ),
                      } satisfies DataTableColumnDef<RoleItem>,
                  ]
                : []),
        ],
        [canManage],
    );

    return (
        <AppLayout title="Roles & Permissions">
            <div className="flex flex-col gap-6">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">Roles &amp; Permissions</h1>
                    <p className="mt-1 text-sm text-muted-foreground">
                        Manage application roles and assign fine-grained permissions.
                    </p>
                </div>

                <Separator />

                <DataTable
                    data={roles}
                    columns={columns}
                    searchPlaceholder="Search roles, descriptions, or permissions..."
                    emptyText="No roles found."
                    renderSubComponent={(role) => (
                        <div className="flex flex-col gap-2 text-sm">
                            <p className="font-medium text-foreground">
                                Permission breakdown for <span className="capitalize">{role.name}</span>
                            </p>
                            {role.permissions.length > 0 ? (
                                <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
                                    {role.permissions.map((permission) => (
                                        <div key={permission.id} className="rounded-md border bg-background px-3 py-2">
                                            <p className="font-medium text-foreground">{permission.name}</p>
                                            <p className="text-xs text-muted-foreground">
                                                {permission.description ?? 'No description'}
                                            </p>
                                        </div>
                                    ))}
                                </div>
                            ) : (
                                <p className="text-xs text-muted-foreground">No permissions attached to this role.</p>
                            )}
                        </div>
                    )}
                    toolbar={
                        canManage ? (
                            <Button asChild size="sm">
                                <Link href="/roles/create">
                                    <Plus />
                                    New role
                                </Link>
                            </Button>
                        ) : null
                    }
                />

                <ConfirmDialog
                    open={deletingRole !== null}
                    onOpenChange={(open) => {
                        if (!open) {
                            setDeletingRole(null);
                        }
                    }}
                    title="Delete role?"
                    description={
                        deletingRole
                            ? `This will permanently delete the "${deletingRole.name}" role and remove it from assigned users.`
                            : ''
                    }
                    confirmLabel="Delete role"
                    processing={deleting}
                    onConfirm={confirmDeleteRole}
                />
            </div>
        </AppLayout>
    );
}
