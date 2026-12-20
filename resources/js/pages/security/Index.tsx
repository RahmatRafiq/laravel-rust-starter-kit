import { router } from '@inertiajs/react';
import { RefreshCw, SlidersHorizontal, X } from 'lucide-react';
import { useMemo, useState } from 'react';

import { DetailGrid } from '@/components/DetailGrid';
import { SecuritySeveritySheet, severityBadgeProps, severityLabel } from '@/components/SecuritySeveritySheet';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Combobox } from '@/components/ui/combobox';
import { DataTable, type DataTableColumnDef } from '@/components/ui/data-table';
import { DatePicker } from '@/components/ui/date-picker';
import { Label } from '@/components/ui/label';
import { Separator } from '@/components/ui/separator';
import AppLayout from '@/layouts/AppLayout';
import { cn, formatDate } from '@/lib/utils';
import type {
    Paginator,
    SecurityEventFilters,
    SecurityEventRow,
    SecuritySeverity,
    SecuritySeverityRule,
    SecuritySummary,
    SecurityUserSummary,
    TableQuery,
} from '@/types';

interface Props {
    events: Paginator<SecurityEventRow>;
    filters: SecurityEventFilters;
    table: TableQuery;
    event_types: string[];
    severities: SecuritySeverity[];
    severity_rules: SecuritySeverityRule[];
    summary: SecuritySummary;
    users: SecurityUserSummary[];
    can: {
        manage: boolean;
    };
}

function applyFilters(changes: Record<string, string | number | null>) {
    const url = new URL(window.location.href);
    for (const [key, value] of Object.entries(changes)) {
        if (value === null || value === '') {
            url.searchParams.delete(key);
        } else {
            url.searchParams.set(key, String(value));
        }
    }
    url.searchParams.delete('page');

    router.get(url.pathname + url.search, {}, { preserveState: true, preserveScroll: true, replace: true });
}

export default function SecurityIndex({
    events,
    filters,
    table,
    event_types,
    severities,
    severity_rules,
    summary,
    users,
    can,
}: Props) {
    const [sheetOpen, setSheetOpen] = useState(false);
    const [reloading, setReloading] = useState(false);

    const hasFilters = Boolean(filters.event || filters.severity || filters.user || filters.from || filters.to);
    const customizedCount = useMemo(() => severity_rules.filter((rule) => rule.customized).length, [severity_rules]);

    const eventOptions = useMemo(
        () =>
            event_types.map((eventType) => ({
                value: eventType,
                label: eventType,
            })),
        [event_types],
    );

    const severityOptions = useMemo(
        () =>
            severities.map((level) => ({
                value: level,
                label: severityLabel(level),
            })),
        [severities],
    );

    const userOptions = useMemo(
        () =>
            users.map((user) => ({
                value: String(user.id),
                label: `${user.name} (${user.email})`,
            })),
        [users],
    );

    const columns = useMemo<DataTableColumnDef<SecurityEventRow>[]>(
        () => [
            {
                accessorKey: 'created_at',
                header: 'Time',
                cell: ({ row }) => (
                    <span className="whitespace-nowrap text-muted-foreground">
                        {formatDate(row.original.created_at, { withTime: true })}
                    </span>
                ),
            },
            {
                accessorKey: 'severity',
                header: 'Severity',
                cell: ({ row }) => {
                    const badge = severityBadgeProps(row.original.severity);
                    return (
                        <Badge variant={badge.variant} className={badge.className}>
                            {severityLabel(row.original.severity)}
                        </Badge>
                    );
                },
            },
            {
                accessorKey: 'event',
                header: 'Event',
                cell: ({ row }) => (
                    <Badge variant="outline" className="font-mono text-xs">
                        {row.original.event}
                    </Badge>
                ),
            },
            {
                id: 'actor',
                header: 'Actor',
                enableSorting: false,
                cell: ({ row }) =>
                    row.original.actor ? (
                        <div className="min-w-0">
                            <p className="truncate font-medium text-foreground">{row.original.actor.name}</p>
                            <p className="truncate text-xs text-muted-foreground">{row.original.actor.email}</p>
                        </div>
                    ) : (
                        <span className="text-xs text-muted-foreground">System / Guest</span>
                    ),
            },
            {
                id: 'target_user',
                header: 'Target',
                enableSorting: false,
                cell: ({ row }) =>
                    row.original.target_user ? (
                        <div className="min-w-0">
                            <p className="truncate font-medium text-foreground">{row.original.target_user.name}</p>
                            <p className="truncate text-xs text-muted-foreground">{row.original.target_user.email}</p>
                        </div>
                    ) : (
                        <span className="text-xs text-muted-foreground">—</span>
                    ),
            },
            {
                accessorKey: 'subject',
                header: 'Subject',
                enableSorting: false,
                cell: ({ row }) =>
                    row.original.subject ? (
                        <span className="font-mono text-xs text-foreground">{row.original.subject}</span>
                    ) : (
                        <span className="text-xs text-muted-foreground">—</span>
                    ),
            },
            {
                accessorKey: 'ip',
                header: 'IP',
                cell: ({ row }) => (
                    <span className="font-mono text-xs text-muted-foreground">{row.original.ip ?? '—'}</span>
                ),
            },
        ],
        [],
    );

    function handleRefresh() {
        setReloading(true);
        router.reload({
            only: ['events', 'summary', 'severity_rules'],
            onFinish: () => setReloading(false),
        });
    }

    return (
        <AppLayout title="Security">
            <div className="flex flex-col gap-6">
                <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">Security</h1>
                        <p className="mt-1 text-sm text-muted-foreground">
                            Audit log of authentication, authorization denials, role and user changes, impersonation,
                            and tracked exports/imports.
                        </p>
                    </div>

                    <div className="flex flex-wrap items-center gap-2">
                        <Button type="button" variant="outline" size="sm" disabled={reloading} onClick={handleRefresh}>
                            <RefreshCw className={cn(reloading && 'animate-spin')} />
                            Refresh
                        </Button>
                        {can.manage && (
                            <Button type="button" variant="outline" size="sm" onClick={() => setSheetOpen(true)}>
                                <SlidersHorizontal />
                                Severity settings
                                {customizedCount > 0 && (
                                    <Badge variant="secondary" className="ml-0.5 px-1.5 py-0 text-[10px]">
                                        {customizedCount}
                                    </Badge>
                                )}
                            </Button>
                        )}
                    </div>
                </div>

                <Separator />

                <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                    <Card className="gap-2 py-4">
                        <CardHeader className="px-4">
                            <CardDescription>Events (24h)</CardDescription>
                            <CardTitle className="text-2xl tabular-nums">{summary.total_24h}</CardTitle>
                        </CardHeader>
                    </Card>
                    <Card className="gap-2 py-4">
                        <CardHeader className="px-4">
                            <CardDescription>Critical &amp; High (24h)</CardDescription>
                            <CardTitle className="text-2xl tabular-nums text-destructive">
                                {summary.critical_high_24h}
                            </CardTitle>
                        </CardHeader>
                    </Card>
                    <Card className="gap-2 py-4">
                        <CardHeader className="px-4">
                            <CardDescription>Warnings (24h)</CardDescription>
                            <CardTitle className="text-2xl tabular-nums text-amber-600 dark:text-amber-400">
                                {summary.warning_24h}
                            </CardTitle>
                        </CardHeader>
                    </Card>
                    <Card className="gap-2 py-4">
                        <CardHeader className="px-4">
                            <CardDescription>Denied &amp; Rate-Limited (24h)</CardDescription>
                            <CardTitle className="text-2xl tabular-nums">{summary.denied_24h}</CardTitle>
                        </CardHeader>
                    </Card>
                </div>

                <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-6">
                    <div className="flex flex-col gap-1.5">
                        <Label>Severity</Label>
                        <Combobox
                            value={filters.severity ?? ''}
                            options={severityOptions}
                            placeholder="All severities"
                            searchPlaceholder="Search severity..."
                            allowClear
                            onValueChange={(value) => applyFilters({ severity: value || null })}
                        />
                    </div>

                    <div className="flex flex-col gap-1.5">
                        <Label>Event</Label>
                        <Combobox
                            value={filters.event ?? ''}
                            options={eventOptions}
                            placeholder="All events"
                            searchPlaceholder="Search events..."
                            allowClear
                            onValueChange={(value) => applyFilters({ event: value || null })}
                        />
                    </div>

                    <div className="flex flex-col gap-1.5">
                        <Label>User</Label>
                        <Combobox
                            value={filters.user ? String(filters.user) : ''}
                            options={userOptions}
                            placeholder="All users"
                            searchPlaceholder="Search users..."
                            allowClear
                            onValueChange={(value) => applyFilters({ user: value || null })}
                        />
                    </div>

                    <div className="flex flex-col gap-1.5">
                        <Label>From</Label>
                        <DatePicker
                            value={filters.from ?? ''}
                            placeholder="Start date"
                            allowClear
                            onValueChange={(value) => applyFilters({ from: value || null })}
                        />
                    </div>

                    <div className="flex flex-col gap-1.5">
                        <Label>To</Label>
                        <DatePicker
                            value={filters.to ?? ''}
                            placeholder="End date"
                            allowClear
                            onValueChange={(value) => applyFilters({ to: value || null })}
                        />
                    </div>

                    <div className="flex items-end">
                        {hasFilters && (
                            <Button
                                type="button"
                                variant="outline"
                                size="sm"
                                className="h-9"
                                onClick={() =>
                                    applyFilters({ severity: null, event: null, user: null, from: null, to: null })
                                }
                            >
                                <X />
                                Clear filters
                            </Button>
                        )}
                    </div>
                </div>

                <DataTable
                    paginator={events}
                    query={table}
                    columns={columns}
                    searchPlaceholder="Search by event, severity, subject, IP, or user..."
                    emptyText="No security events found."
                    renderSubComponent={(row) => (
                        <div className="flex flex-col gap-3">
                            <DetailGrid
                                items={[
                                    {
                                        key: 'severity',
                                        title: 'Severity',
                                        subtitle: severityLabel(row.severity),
                                    },
                                    {
                                        key: 'user_agent',
                                        title: 'User Agent',
                                        subtitle: row.user_agent ?? '—',
                                        subtitleClassName: 'break-all font-mono',
                                    },
                                    {
                                        key: 'ip',
                                        title: 'IP Address',
                                        subtitle: row.ip ?? '—',
                                        subtitleClassName: 'font-mono',
                                    },
                                    {
                                        key: 'subject',
                                        title: 'Subject',
                                        subtitle: row.subject ?? '—',
                                        subtitleClassName: 'break-all font-mono',
                                    },
                                ]}
                            />
                            <div className="rounded-md border bg-background p-3">
                                <p className="mb-1.5 text-xs font-medium text-foreground">Metadata</p>
                                <pre className="overflow-x-auto font-mono text-xs text-muted-foreground">
                                    {JSON.stringify(row.metadata ?? {}, null, 2)}
                                </pre>
                            </div>
                        </div>
                    )}
                />
            </div>

            {can.manage && (
                <SecuritySeveritySheet
                    open={sheetOpen}
                    onOpenChange={setSheetOpen}
                    rules={severity_rules}
                    severities={severities}
                />
            )}
        </AppLayout>
    );
}
