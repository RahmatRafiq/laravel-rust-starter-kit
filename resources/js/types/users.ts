export interface UserRow {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    created_at: string;
    roles: string[];
    can: {
        update: boolean;
        delete: boolean;
    };
}

export interface UserFormData {
    id: number;
    name: string;
    email: string;
}
