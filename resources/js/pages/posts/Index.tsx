import { Link, router } from '@inertiajs/react';
import { Archive, ArchiveRestore, Pencil, Plus, Trash2 } from 'lucide-react';
import { useCallback, useMemo, useState } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { DetailGrid } from '@/components/DetailGrid';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { DataTable, type DataTableColumnDef } from '@/components/ui/data-table';
import { Separator } from '@/components/ui/separator';
import AppLayout from '@/layouts/AppLayout';
import { cn } from '@/lib/utils';
import type { Paginator, PostCounts, PostRow, PostView, TableQuery } from '@/types';

interface Props {
    posts: Paginator<PostRow>;
    filters: {
        view: PostView;
    };
    table: TableQuery;
    counts: PostCounts;
}

export default function PostsIndex({ posts, filters, table, counts }: Props) {
    const [deletingPost, setDeletingPost] = useState<PostRow | null>(null);
    const [deleting, setDeleting] = useState(false);

    const moveToTrash = useCallback((post: PostRow) => {
        router.delete(`/posts/${post.id}`, { preserveScroll: true });
    }, []);

    const restorePost = useCallback((post: PostRow) => {
        router.post(`/posts/${post.id}/restore`, {}, { preserveScroll: true });
    }, []);

    const confirmForceDelete = useCallback(() => {
        if (!deletingPost) {
            return;
        }
        setDeleting(true);
        router.delete(`/posts/${deletingPost.id}/force`, {
            preserveScroll: true,
            onFinish: () => {
                setDeleting(false);
                setDeletingPost(null);
            },
        });
    }, [deletingPost]);

    const columns = useMemo<DataTableColumnDef<PostRow>[]>(
        () => [
            {
                accessorKey: 'title',
                header: 'Title',
                cell: ({ row }) => (
                    <div className="max-w-sm">
                        <p className="truncate font-medium text-foreground">{row.original.title}</p>
                        <p className="truncate text-xs text-muted-foreground">{row.original.body}</p>
                    </div>
                ),
            },
            {
                id: 'category',
                accessorFn: (row) => row.category?.name ?? 'Uncategorized',
                header: 'Category',
                enableSorting: false,
                cell: ({ row }) =>
                    row.original.category ? (
                        <Badge variant="outline">{row.original.category.name}</Badge>
                    ) : (
                        <span className="text-xs text-muted-foreground">Uncategorized</span>
                    ),
            },
            {
                id: 'author',
                accessorFn: (row) => row.author.name,
                header: 'Author',
                enableSorting: false,
                cell: ({ row }) => <span className="text-sm text-foreground">{row.original.author.name}</span>,
            },
            {
                id: 'published',
                accessorFn: (row) => (row.deleted_at ? 'Trashed' : row.published ? 'Published' : 'Draft'),
                header: 'Status',
                cell: ({ row }) => {
                    if (row.original.deleted_at) {
                        return <Badge variant="destructive">Trashed</Badge>;
                    }
                    return row.original.published ? (
                        <Badge variant="default">Published</Badge>
                    ) : (
                        <Badge variant="secondary">Draft</Badge>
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
                    const post = row.original;

                    return (
                        <div className="flex items-center justify-end gap-1">
                            {!post.deleted_at ? (
                                <>
                                    {post.can.update && (
                                        <Button asChild variant="ghost" size="sm">
                                            <Link href={`/posts/${post.id}/edit`} prefetch>
                                                <Pencil />
                                                Edit
                                            </Link>
                                        </Button>
                                    )}
                                    {post.can.delete && (
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="sm"
                                            className="text-destructive hover:text-destructive"
                                            onClick={() => moveToTrash(post)}
                                        >
                                            <Archive />
                                            Trash
                                        </Button>
                                    )}
                                </>
                            ) : (
                                <>
                                    {post.can.restore && (
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="sm"
                                            onClick={() => restorePost(post)}
                                        >
                                            <ArchiveRestore />
                                            Restore
                                        </Button>
                                    )}
                                    {post.can.force_delete && (
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="sm"
                                            className="text-destructive hover:text-destructive"
                                            onClick={() => setDeletingPost(post)}
                                        >
                                            <Trash2 />
                                            Delete forever
                                        </Button>
                                    )}
                                </>
                            )}
                        </div>
                    );
                },
            },
        ],
        [moveToTrash, restorePost],
    );

    const tabs: { key: PostView; label: string; count: number }[] = [
        { key: 'active', label: 'Active', count: counts.active },
        { key: 'trashed', label: 'Trash', count: counts.trashed },
        { key: 'all', label: 'All', count: counts.all },
    ];

    return (
        <AppLayout title="Posts">
            <div className="flex flex-col gap-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">Posts</h1>
                        <p className="mt-1 text-sm text-muted-foreground">
                            Demo CRUD showcasing soft deletes, restore, hard delete, inline Combobox categories, and
                            DataTable controls.
                        </p>
                    </div>
                </div>

                <div className="flex flex-wrap items-center gap-2 border-b pb-3">
                    {tabs.map((tab) => {
                        const active = filters.view === tab.key;

                        return (
                            <Link
                                key={tab.key}
                                href={`/posts?view=${tab.key}`}
                                prefetch
                                preserveScroll
                                className={cn(
                                    'inline-flex items-center gap-2 rounded-md px-3 py-1.5 text-sm font-medium transition-colors',
                                    active
                                        ? 'bg-primary text-primary-foreground shadow-xs'
                                        : 'bg-muted/60 text-muted-foreground hover:bg-muted hover:text-foreground',
                                )}
                            >
                                <span>{tab.label}</span>
                                <span
                                    className={cn(
                                        'rounded-sm px-1.5 py-0.5 text-xs',
                                        active
                                            ? 'bg-primary-foreground/15 text-primary-foreground'
                                            : 'bg-background text-foreground',
                                    )}
                                >
                                    {tab.count}
                                </span>
                            </Link>
                        );
                    })}
                </div>

                <Separator />

                <DataTable
                    data={posts.data}
                    server={{ paginator: posts, query: table }}
                    columns={columns}
                    searchPlaceholder="Search posts by title, category, author, or status..."
                    emptyText={
                        filters.view === 'trashed'
                            ? 'Trash is empty.'
                            : filters.view === 'active'
                              ? 'No active posts found.'
                              : 'No posts found.'
                    }
                    renderSubComponent={(post) => (
                        <div className="flex flex-col gap-3 text-sm">
                            <p className="leading-relaxed text-foreground">{post.body}</p>
                            <DetailGrid
                                columns={4}
                                items={[
                                    {
                                        key: 'author',
                                        title: 'Author',
                                        subtitle: `${post.author.name} (${post.author.email})`,
                                    },
                                    {
                                        key: 'category',
                                        title: 'Category',
                                        subtitle: post.category?.name ?? 'Uncategorized',
                                    },
                                    {
                                        key: 'created',
                                        title: 'Created',
                                        subtitle: post.created_at,
                                    },
                                    {
                                        key: 'updated',
                                        title: post.deleted_at ? 'Deleted at' : 'Updated',
                                        subtitle: post.deleted_at ?? post.updated_at,
                                        subtitleClassName: post.deleted_at ? 'text-destructive' : undefined,
                                    },
                                ]}
                            />
                        </div>
                    )}
                    toolbar={
                        <Button asChild size="sm">
                            <Link href="/posts/create" prefetch>
                                <Plus />
                                New post
                            </Link>
                        </Button>
                    }
                />

                <ConfirmDialog
                    open={deletingPost !== null}
                    onOpenChange={(open) => {
                        if (!open) {
                            setDeletingPost(null);
                        }
                    }}
                    title="Delete post forever?"
                    description={
                        deletingPost
                            ? `This will permanently delete "${deletingPost.title}". This action cannot be undone.`
                            : ''
                    }
                    confirmLabel="Delete forever"
                    processing={deleting}
                    onConfirm={confirmForceDelete}
                />
            </div>
        </AppLayout>
    );
}
