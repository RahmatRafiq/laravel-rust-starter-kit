export interface User {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface SharedData {
    name: string;
    auth: {
        user: User | null;
    };
    status: string | null;
    [key: string]: unknown;
}
