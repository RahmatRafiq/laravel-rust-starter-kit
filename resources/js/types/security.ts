export type SecuritySeverity = 'info' | 'warning' | 'high' | 'critical';

export interface SecurityUserSummary {
    id: number;
    name: string;
    email: string;
}

export interface SecurityEventRow {
    id: number;
    event: string;
    severity: SecuritySeverity;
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
    severity: string | null;
    user: number | null;
    from: string | null;
    to: string | null;
}

export interface SecuritySeverityRule {
    event: string;
    severity: SecuritySeverity;
    default_severity: SecuritySeverity;
    customized: boolean;
}

export interface SecuritySummary {
    total_24h: number;
    critical_high_24h: number;
    warning_24h: number;
    denied_24h: number;
}
