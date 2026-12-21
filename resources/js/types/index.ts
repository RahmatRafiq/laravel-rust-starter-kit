export interface User {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface Impersonator {
    id: number;
    name: string;
    email: string;
}

export interface AuthPermissions {
    roles: {
        view: boolean;
        manage: boolean;
    };
    users: {
        view: boolean;
    };
    security: {
        view: boolean;
        manage: boolean;
    };
    list: string[];
}

export interface SharedData {
    name: string;
    auth: {
        user: User | null;
        impersonating: Impersonator | null;
        roles: string[];
        permissions: AuthPermissions;
    };
    [key: string]: unknown;
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    per_page: number;
    total: number;
}

export interface TableQuery {
    search: string | null;
    sort: string | null;
    direction: 'asc' | 'desc';
    per_page: number;
}

export interface ImportRowError {
    row: number;
    message: string;
}

export interface ImportReport {
    table: string;
    total_rows: number;
    imported_count: number;
    failed_count: number;
    errors: ImportRowError[];
}

export type * from './posts';
export type * from './roles';
export type * from './security';
export type * from './users';
