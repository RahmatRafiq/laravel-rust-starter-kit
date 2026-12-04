import { Link, router } from '@inertiajs/react';
import { Pencil, Plus, Trash2 } from 'lucide-react';
import { useMemo, useState } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { DataTable, type DataTableColumnDef } from '@/components/ui/data-table';
import PostsLayout from '@/layouts/PostsLayout';
import type { CategoryRow, Paginator, TableQuery } from '@/types';
import { formatDate } from '@/lib/utils';

interface Props {
    categories: Paginator<CategoryRow>;
    table: TableQuery;
    can_manage: boolean;
}

export default function CategoriesIndex({ categories, table, can_manage: canManage }: Props) {
    const [deletingCategory, setDeletingCategory] = useState<CategoryRow | null>(null);
    const [deleting, setDeleting] = useState(false);

    function confirmDeleteCategory() {
        if (!deletingCategory) {
            return;
        }
        setDeleting(true);
        router.delete(`/categories/${deletingCategory.id}`, {
            preserveScroll: true,
            onFinish: () => {
                setDeleting(false);
                setDeletingCategory(null);
            },
        });
    }

    const columns = useMemo<DataTableColumnDef<CategoryRow>[]>(
        () => [
            {
                accessorKey: 'name',
                header: 'Name',
                cell: ({ row }) => <span className="font-medium text-foreground">{row.original.name}</span>,
            },
            {
                accessorKey: 'posts_count',
                header: 'Posts',
                enableSorting: false,
                cell: ({ row }) => (
                    <Badge variant="secondary">
                        {row.original.posts_count} {row.original.posts_count === 1 ? 'post' : 'posts'}
                    </Badge>
                ),
            },
            {
                accessorKey: 'created_at',
                header: 'Created',
                cell: ({ row }) => <span className="text-muted-foreground">{formatDate(row.original.created_at)}</span>,
            },
            ...(canManage
                ? [
                      {
                          id: 'actions',
                          header: '',
                          enableHiding: false,
                          enableSorting: false,
                          cell: ({ row }) => (
                              <div className="flex items-center justify-end gap-1">
                                  <Button asChild variant="ghost" size="sm">
                                      <Link href={`/categories/${row.original.id}/edit`} prefetch>
                                          <Pencil />
                                          Edit
                                      </Link>
                                  </Button>
                                  <Button
                                      type="button"
                                      variant="ghost"
                                      size="sm"
                                      className="text-destructive hover:text-destructive"
                                      onClick={() => setDeletingCategory(row.original)}
                                  >
                                      <Trash2 />
                                      Delete
                                  </Button>
                              </div>
                          ),
                      } satisfies DataTableColumnDef<CategoryRow>,
                  ]
                : []),
        ],
        [canManage],
    );

    return (
        <PostsLayout title="Categories">
            <DataTable
                paginator={categories}
                query={table}
                columns={columns}
                searchPlaceholder="Search categories..."
                emptyText="No categories found."
                toolbar={
                    <Button asChild size="sm">
                        <Link href="/categories/create" prefetch>
                            <Plus />
                            New category
                        </Link>
                    </Button>
                }
            />

            <ConfirmDialog
                open={deletingCategory !== null}
                onOpenChange={(open) => {
                    if (!open) {
                        setDeletingCategory(null);
                    }
                }}
                title="Delete category?"
                description={
                    deletingCategory
                        ? `This will permanently delete "${deletingCategory.name}". Its posts will become uncategorized.`
                        : ''
                }
                confirmLabel="Delete category"
                processing={deleting}
                onConfirm={confirmDeleteCategory}
            />
        </PostsLayout>
    );
}
