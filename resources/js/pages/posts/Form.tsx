import { Link, router, useForm } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import { type FormEvent, useEffect, useMemo, useRef } from 'react';

import { InputError } from '@/components/InputError';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Combobox } from '@/components/ui/combobox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AppLayout from '@/layouts/AppLayout';
import type { CategoryItem, PostFormData } from '@/types';

interface Props {
    post: PostFormData | null;
    categories: CategoryItem[];
}

export default function PostForm({ post, categories }: Props) {
    const isEditing = post !== null;
    const pendingCategoryName = useRef<string | null>(null);

    const form = useForm({
        title: post?.title ?? '',
        body: post?.body ?? '',
        category_id: post?.category_id ?? null,
        published: post?.published ?? true,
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

        if (isEditing) {
            form.patch(`/posts/${post.id}`);
            return;
        }

        form.post('/posts');
    }

    const categoryOptions = useMemo(
        () =>
            categories.map((category) => ({
                value: String(category.id),
                label: category.name,
            })),
        [categories],
    );

    const pageTitle = isEditing ? `Edit post: ${post.title}` : 'Create post';

    return (
        <AppLayout title={isEditing ? 'Edit post' : 'Create post'}>
            <div className="flex flex-col gap-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">{pageTitle}</h1>
                        <p className="mt-1 text-sm text-muted-foreground">
                            Pick an existing category or create one inline with the Combobox.
                        </p>
                    </div>
                    <Button asChild variant="outline" size="sm">
                        <Link href="/posts">
                            <ArrowLeft />
                            Back to posts
                        </Link>
                    </Button>
                </div>

                <Card>
                    <CardHeader>
                        <CardTitle>{isEditing ? 'Post details' : 'New post'}</CardTitle>
                        <CardDescription>Fill out the post content and publishing status below.</CardDescription>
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
                                    {form.processing ? 'Saving...' : isEditing ? 'Update post' : 'Create post'}
                                </Button>
                                <Button asChild type="button" variant="outline">
                                    <Link href="/posts">Cancel</Link>
                                </Button>
                            </div>
                        </form>
                    </CardContent>
                </Card>
            </div>
        </AppLayout>
    );
}
