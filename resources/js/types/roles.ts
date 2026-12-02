export interface RoleOption {
    id: number;
    name: string;
    description: string | null;
}

export interface PermissionItem {
    id: number;
    name: string;
    description: string | null;
}

export interface RoleItem extends RoleOption {
    users_count: number;
    permissions: PermissionItem[];
}

export interface RoleFormData extends RoleOption {
    permission_ids: number[];
}

export interface UserWithRoles {
    id: number;
    name: string;
    email: string;
    roles: RoleOption[];
}
