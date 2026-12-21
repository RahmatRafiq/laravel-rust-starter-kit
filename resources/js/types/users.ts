import type { RoleOption } from './roles';

export type UserRole = Pick<RoleOption, 'id' | 'name'>;

export interface UserRow {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    created_at: string;
    roles: UserRole[];
    can: {
        update: boolean;
        delete: boolean;
        impersonate: boolean;
    };
}

export interface UserFormData {
    id: number;
    name: string;
    email: string;
}
