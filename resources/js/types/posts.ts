export type PostView = 'active' | 'trashed' | 'all';

export interface CategoryItem {
    id: number;
    name: string;
}

export interface CategoryRow {
    id: number;
    name: string;
    posts_count: number;
    created_at: string;
}

export interface PostAuthor {
    id: number;
    name: string;
    email: string;
}

export interface PostAbilities {
    update: boolean;
    delete: boolean;
    restore: boolean;
    force_delete: boolean;
}

export interface PostRow {
    id: number;
    title: string;
    body: string;
    published: boolean;
    created_at: string;
    updated_at: string;
    deleted_at: string | null;
    author: PostAuthor;
    category: CategoryItem | null;
    can: PostAbilities;
}

export interface PostCounts {
    active: number;
    trashed: number;
    all: number;
}

export interface PostFormData {
    id: number;
    title: string;
    body: string;
    category_id: number | null;
    published: boolean;
}
