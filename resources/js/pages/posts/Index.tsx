import { Link, router } from '@inertiajs/react';
import { Archive, ArchiveRestore, Download, Eye, Pencil, Plus, Trash2, Upload } from 'lucide-react';
import { useCallback, useMemo, useState } from 'react';

import { ConfirmDialog } from '@/components/ConfirmDialog';
import { CsvImportDialog } from '@/components/CsvImportDialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { DataTable, type DataTableColumnDef } from '@/components/ui/data-table';
import { Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import PostsLayout from '@/layouts/PostsLayout';
import { cn, formatDate } from '@/lib/utils';
import type { Paginator, PostCounts, PostRow, PostView, TableQuery } from '@/types';

interface Props {
    posts: Paginator<PostRow>;
    filters: {
        view: PostView;
    };
    table: TableQuery;
    counts: PostCounts;
    trash_retention_days: number;
    can: {
        create: boolean;
        export: boolean;
    };
}

const POSTS_SAMPLE_CSV = 'title,body,category,published\nHello World,"Post content",Rust,true';

function PostStatusBadge({ post }: { post: PostRow }) {
    if (post.deleted_at) {
        return <Badge variant="destructive">Trashed</Badge>;
    }
    return post.published ? <Badge variant="default">Published</Badge> : <Badge variant="secondary">Draft</Badge>;
}

export default function PostsIndex({ posts, filters, table, counts, trash_retention_days, can }: Props) {
    // Kept separate from `previewOpen` so the sheet still has content while it animates closed.
    const [previewingPost, setPreviewingPost] = useState<PostRow | null>(null);
    const [previewOpen, setPreviewOpen] = useState(false);
    const [importOpen, setImportOpen] = useState(false);

    function exportPosts() {
        const url = new URL(window.location.href);
        const params = new URLSearchParams();
        for (const key of ['view', 'search', 'sort', 'direction']) {
            const value = url.searchParams.get(key);
            if (value) {
                params.set(key, value);
            }
        }
        const query = params.toString();
        window.location.href = query ? `/posts/export?${query}` : '/posts/export';
    }

    const openPreview = useCallback((post: PostRow) => {
        setPreviewingPost(post);
        setPreviewOpen(true);
    }, []);
    const [trashingPost, setTrashingPost] = useState<PostRow | null>(null);
    const [trashing, setTrashing] = useState(false);
    const [deletingPost, setDeletingPost] = useState<PostRow | null>(null);
    const [deleting, setDeleting] = useState(false);

    const confirmTrashPost = useCallback(() => {
        if (!trashingPost) {
            return;
        }
        const postId = trashingPost.id;
        setTrashing(true);
        router.delete(`/posts/${postId}`, {
            preserveScroll: true,
            onSuccess: () => {
                if (previewingPost?.id === postId) {
                    setPreviewOpen(false);
                }
            },
            onFinish: () => {
                setTrashing(false);
                setTrashingPost(null);
            },
        });
    }, [previewingPost, trashingPost]);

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
                cell: ({ row }) => <PostStatusBadge post={row.original} />,
            },
            {
                id: 'actions',
                header: '',
                enableHiding: false,
                enableSorting: false,
                cell: ({ row }) => {
                    const post = row.original;

                    return (
                        <div className="flex items-center justify-end gap-1">
                            <Button type="button" variant="ghost" size="sm" onClick={() => openPreview(post)}>
                                <Eye />
                                Preview
                            </Button>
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
                                            onClick={() => setTrashingPost(post)}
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
        [openPreview, restorePost],
    );

    const tabs: { key: PostView; label: string; count: number }[] = [
        { key: 'active', label: 'Active', count: counts.active },
        { key: 'trashed', label: 'Trash', count: counts.trashed },
        { key: 'all', label: 'All', count: counts.all },
    ];

    return (
        <PostsLayout title="Posts">
            <div className="flex flex-col gap-6">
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

                {filters.view === 'trashed' && (
                    <p className="text-sm text-muted-foreground">
                        Posts in the trash are deleted forever after {trash_retention_days} days.
                    </p>
                )}

                <DataTable
                    paginator={posts}
                    query={table}
                    columns={columns}
                    searchPlaceholder="Search posts by title, category, author, or status..."
                    emptyText={
                        filters.view === 'trashed'
                            ? 'Trash is empty.'
                            : filters.view === 'active'
                              ? 'No active posts found.'
                              : 'No posts found.'
                    }
                    toolbar={
                        <div className="flex flex-wrap items-center gap-2">
                            {can.export && (
                                <Button type="button" variant="outline" size="sm" onClick={exportPosts}>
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
                                    <Link href="/posts/create" prefetch>
                                        <Plus />
                                        New post
                                    </Link>
                                </Button>
                            )}
                        </div>
                    }
                />

                <CsvImportDialog
                    open={importOpen}
                    onOpenChange={setImportOpen}
                    title="Import posts from CSV"
                    description="Upload a CSV file containing post rows. Valid rows are imported and invalid rows are reported below."
                    action="/posts/import"
                    sampleCsv={POSTS_SAMPLE_CSV}
                />

                <Sheet open={previewOpen} onOpenChange={setPreviewOpen}>
                    {previewingPost && (
                        <SheetContent className="sm:max-w-lg">
                            <SheetHeader>
                                <div className="flex flex-wrap items-center gap-2">
                                    <PostStatusBadge post={previewingPost} />
                                    {previewingPost.category && (
                                        <Badge variant="outline">{previewingPost.category.name}</Badge>
                                    )}
                                </div>
                                <SheetTitle className="pr-8 text-lg">{previewingPost.title}</SheetTitle>
                                <SheetDescription>
                                    By {previewingPost.author.name} ·{' '}
                                    {formatDate(previewingPost.created_at, { withTime: true })}
                                </SheetDescription>
                            </SheetHeader>

                            <div className="flex-1 overflow-y-auto px-4">
                                <p className="text-sm leading-relaxed whitespace-pre-wrap text-foreground">
                                    {previewingPost.body}
                                </p>
                            </div>

                            <dl className="grid grid-cols-2 gap-4 px-4 text-sm">
                                <div>
                                    <dt className="text-muted-foreground">Updated</dt>
                                    <dd className="text-foreground">
                                        {formatDate(previewingPost.updated_at, { withTime: true })}
                                    </dd>
                                </div>
                                {previewingPost.deleted_at && (
                                    <div>
                                        <dt className="text-muted-foreground">Deleted at</dt>
                                        <dd className="text-destructive">
                                            {formatDate(previewingPost.deleted_at, { withTime: true })}
                                        </dd>
                                    </div>
                                )}
                            </dl>

                            {previewingPost.can.update && (
                                <SheetFooter className="border-t">
                                    <Button asChild size="sm">
                                        <Link href={`/posts/${previewingPost.id}/edit`} prefetch>
                                            <Pencil />
                                            Edit post
                                        </Link>
                                    </Button>
                                </SheetFooter>
                            )}
                        </SheetContent>
                    )}
                </Sheet>

                <ConfirmDialog
                    open={trashingPost !== null}
                    onOpenChange={(open) => {
                        if (!open) {
                            setTrashingPost(null);
                        }
                    }}
                    title="Move post to trash?"
                    description={
                        trashingPost
                            ? `"${trashingPost.title}" will be moved to trash and permanently deleted after ${trash_retention_days} days unless restored.`
                            : ''
                    }
                    confirmLabel="Move to trash"
                    variant="destructive"
                    processing={trashing}
                    onConfirm={confirmTrashPost}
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
        </PostsLayout>
    );
}
