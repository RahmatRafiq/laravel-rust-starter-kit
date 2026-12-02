import { Link, router, useForm, usePage } from '@inertiajs/react';
import { Archive, ArchiveRestore, Pencil, Plus, Trash2, X } from 'lucide-react';
import { type FormEvent, useCallback, useEffect, useMemo, useRef, useState } from 'react';

import { InputError } from '@/components/InputError';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Combobox } from '@/components/ui/combobox';
import { DataTable, type DataTableColumnDef } from '@/components/ui/data-table';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Separator } from '@/components/ui/separator';
import AppLayout from '@/layouts/AppLayout';
import { cn } from '@/lib/utils';

type PostView = 'active' | 'trashed' | 'all';

interface CategoryItem {
    id: number;
    name: string;
}

interface PostRow {
    id: number;
    title: string;
    body: string;
    published: boolean;
    created_at: string;
    updated_at: string;
    deleted_at: string | null;
    author: {
        id: number;
        name: string;
        email: string;
    };
    category: {
        id: number;
        name: string;
    } | null;
    can: {
        update: boolean;
        delete: boolean;
        restore: boolean;
        force_delete: boolean;
    };
}

interface Props {
    posts: PostRow[];
    categories: CategoryItem[];
    filters: {
        view: PostView;
    };
    counts: {
        active: number;
        trashed: number;
        all: number;
    };
}

export default function PostsIndex({ posts, categories, filters, counts }: Props) {
    const { status } = usePage().props;
    const [showCreateForm, setShowCreateForm] = useState(false);
    const [editingPost, setEditingPost] = useState<PostRow | null>(null);
    const pendingCategoryName = useRef<string | null>(null);

    const form = useForm({
        title: '',
        body: '',
        category_id: null as number | null,
        published: true,
    });

    useEffect(() => {
        if (!pendingCategoryName.current) {
            return;
        }
        const match = categories.find(
            (category) => category.name.toLowerCase() === pendingCategoryName.current?.toLowerCase(),
        );
        if (match) {
            form.setData('category_id', match.id);
            pendingCategoryName.current = null;
        }
    }, [categories, form]);

    function startCreate() {
        setEditingPost(null);
        form.setData({ title: '', body: '', category_id: null, published: true });
        form.clearErrors();
        setShowCreateForm(true);
    }

    const startEdit = useCallback(
        (post: PostRow) => {
            setShowCreateForm(false);
            setEditingPost(post);
            form.setData({
                title: post.title,
                body: post.body,
                category_id: post.category?.id ?? null,
                published: post.published,
            });
            form.clearErrors();
        },
        [form],
    );

    function cancelForm() {
        setShowCreateForm(false);
        setEditingPost(null);
        form.reset();
        form.clearErrors();
    }

    function createCategoryInline(name: string) {
        pendingCategoryName.current = name;
        return new Promise<void>((resolve) => {
            router.post(
                '/categories',
                { name },
                {
                    preserveScroll: true,
                    onError: () => {
                        pendingCategoryName.current = null;
                    },
                    onFinish: () => resolve(),
                },
            );
        });
    }

    function submitForm(event: FormEvent) {
        event.preventDefault();

        if (editingPost) {
            form.patch(`/posts/${editingPost.id}`, {
                preserveScroll: true,
                onSuccess: () => cancelForm(),
            });
            return;
        }

        form.post('/posts', {
            preserveScroll: true,
            onSuccess: () => cancelForm(),
        });
    }

    const moveToTrash = useCallback((post: PostRow) => {
        router.delete(`/posts/${post.id}`, { preserveScroll: true });
    }, []);

    const restorePost = useCallback((post: PostRow) => {
        router.post(`/posts/${post.id}/restore`, {}, { preserveScroll: true });
    }, []);

    const forceDeletePost = useCallback((post: PostRow) => {
        router.delete(`/posts/${post.id}/force`, { preserveScroll: true });
    }, []);

    const categoryOptions = useMemo(
        () =>
            categories.map((category) => ({
                value: String(category.id),
                label: category.name,
            })),
        [categories],
    );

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
                cell: ({ row }) => <span className="text-sm text-foreground">{row.original.author.name}</span>,
            },
            {
                id: 'status',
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
                                        <Button type="button" variant="ghost" size="sm" onClick={() => startEdit(post)}>
                                            <Pencil />
                                            Edit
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
                                            onClick={() => forceDeletePost(post)}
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
        [forceDeletePost, moveToTrash, restorePost, startEdit],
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

                {status && (
                    <Alert variant="success">
                        <AlertDescription>{status}</AlertDescription>
                    </Alert>
                )}

                {(showCreateForm || editingPost) && (
                    <Card>
                        <CardHeader className="flex flex-row items-start justify-between gap-4">
                            <div>
                                <CardTitle>{editingPost ? `Edit post: ${editingPost.title}` : 'Create post'}</CardTitle>
                                <CardDescription>
                                    Pick an existing category or create one inline with the Combobox.
                                </CardDescription>
                            </div>
                            <Button type="button" variant="ghost" size="icon" onClick={cancelForm} aria-label="Close">
                                <X className="size-4" />
                            </Button>
                        </CardHeader>
                        <CardContent>
                            <form onSubmit={submitForm} className="flex max-w-2xl flex-col gap-4">
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <div className="grid gap-2">
                                        <Label htmlFor="post-title">Title</Label>
                                        <Input
                                            id="post-title"
                                            value={form.data.title}
                                            onChange={(event) => form.setData('title', event.target.value)}
                                            placeholder="Post title"
                                            required
                                            aria-invalid={Boolean(form.errors.title)}
                                        />
                                        <InputError message={form.errors.title} />
                                    </div>

                                    <div className="grid gap-2">
                                        <Label>Category</Label>
                                        <Combobox
                                            options={categoryOptions}
                                            value={form.data.category_id ? String(form.data.category_id) : ''}
                                            onValueChange={(value) =>
                                                form.setData('category_id', value ? Number(value) : null)
                                            }
                                            onCreate={createCategoryInline}
                                            createLabel={(query) => `Create category "${query}"`}
                                            placeholder="Select or create category..."
                                            searchPlaceholder="Search categories..."
                                            allowClear
                                        />
                                        <InputError message={form.errors.category_id} />
                                    </div>
                                </div>

                                <div className="grid gap-2">
                                    <Label htmlFor="post-body">Body</Label>
                                    <textarea
                                        id="post-body"
                                        rows={4}
                                        value={form.data.body}
                                        onChange={(event) => form.setData('body', event.target.value)}
                                        placeholder="Write post content..."
                                        required
                                        className="flex min-h-24 w-full rounded-md border border-input bg-transparent px-3 py-2 text-sm shadow-xs transition-[color,box-shadow] outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 dark:bg-input/30"
                                    />
                                    <InputError message={form.errors.body} />
                                </div>

                                <label className="flex items-center gap-2 text-sm select-none">
                                    <input
                                        type="checkbox"
                                        checked={form.data.published}
                                        onChange={(event) => form.setData('published', event.target.checked)}
                                        className="size-4 rounded border border-input accent-primary"
                                    />
                                    <span>Published</span>
                                </label>

                                <div className="flex items-center gap-2">
                                    <Button type="submit" disabled={form.processing}>
                                        {form.processing ? 'Saving...' : editingPost ? 'Update post' : 'Create post'}
                                    </Button>
                                    <Button type="button" variant="outline" onClick={cancelForm}>
                                        Cancel
                                    </Button>
                                </div>
                            </form>
                        </CardContent>
                    </Card>
                )}

                <Separator />

                <DataTable
                    data={posts}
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
                            <div className="grid gap-2 text-xs text-muted-foreground sm:grid-cols-2 lg:grid-cols-4">
                                <div className="rounded-md border bg-background px-3 py-2">
                                    <span className="block font-medium text-foreground">Author</span>
                                    <span>
                                        {post.author.name} ({post.author.email})
                                    </span>
                                </div>
                                <div className="rounded-md border bg-background px-3 py-2">
                                    <span className="block font-medium text-foreground">Category</span>
                                    <span>{post.category?.name ?? 'Uncategorized'}</span>
                                </div>
                                <div className="rounded-md border bg-background px-3 py-2">
                                    <span className="block font-medium text-foreground">Created</span>
                                    <span>{post.created_at}</span>
                                </div>
                                <div className="rounded-md border bg-background px-3 py-2">
                                    <span className="block font-medium text-foreground">
                                        {post.deleted_at ? 'Deleted at' : 'Updated'}
                                    </span>
                                    <span className={post.deleted_at ? 'text-destructive' : undefined}>
                                        {post.deleted_at ?? post.updated_at}
                                    </span>
                                </div>
                            </div>
                        </div>
                    )}
                    toolbar={
                        !showCreateForm && !editingPost ? (
                            <Button type="button" size="sm" onClick={startCreate}>
                                <Plus />
                                New post
                            </Button>
                        ) : null
                    }
                />
            </div>
        </AppLayout>
    );
}
