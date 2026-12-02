import { Link, useForm } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import type { FormEvent } from 'react';

import { InputError } from '@/components/InputError';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import PostsLayout from '@/layouts/PostsLayout';
import type { CategoryItem } from '@/types';

interface Props {
    category: CategoryItem | null;
}

export default function CategoryForm({ category }: Props) {
    const isEditing = category !== null;
    const form = useForm({ name: category?.name ?? '' });

    function submitForm(event: FormEvent) {
        event.preventDefault();

        if (isEditing) {
            form.patch(`/categories/${category.id}`);
            return;
        }

        form.post('/categories');
    }

    return (
        <PostsLayout title={isEditing ? 'Edit category' : 'Create category'}>
            <div className="flex flex-col gap-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <h2 className="text-lg font-semibold tracking-tight">
                        {isEditing ? `Edit category: ${category.name}` : 'Create category'}
                    </h2>
                    <Button asChild variant="outline" size="sm">
                        <Link href="/categories">
                            <ArrowLeft />
                            Back to categories
                        </Link>
                    </Button>
                </div>

                <Card>
                    <CardHeader>
                        <CardTitle>{isEditing ? 'Category details' : 'New category'}</CardTitle>
                        <CardDescription>Categories group posts and are shared by every author.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submitForm} className="flex max-w-md flex-col gap-4">
                            <div className="grid gap-2">
                                <Label htmlFor="category-name">Name</Label>
                                <Input
                                    id="category-name"
                                    value={form.data.name}
                                    onChange={(event) => form.setData('name', event.target.value)}
                                    placeholder="Category name"
                                    required
                                    aria-invalid={Boolean(form.errors.name)}
                                />
                                <InputError message={form.errors.name} />
                            </div>

                            <div className="flex items-center gap-2">
                                <Button type="submit" disabled={form.processing}>
                                    {form.processing ? 'Saving...' : isEditing ? 'Update category' : 'Create category'}
                                </Button>
                                <Button asChild type="button" variant="outline">
                                    <Link href="/categories">Cancel</Link>
                                </Button>
                            </div>
                        </form>
                    </CardContent>
                </Card>
            </div>
        </PostsLayout>
    );
}
