export interface SecurityUserSummary {
    id: number;
    name: string;
    email: string;
}

export interface SecurityEventRow {
    id: number;
    event: string;
    subject: string | null;
    ip: string | null;
    user_agent: string | null;
    metadata: Record<string, unknown>;
    created_at: string;
    actor: SecurityUserSummary | null;
    target_user: SecurityUserSummary | null;
}

export interface SecurityEventFilters {
    event: string | null;
    user: number | null;
    from: string | null;
    to: string | null;
}
