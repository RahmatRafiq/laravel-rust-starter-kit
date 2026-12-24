import { router } from '@inertiajs/react';
import { RefreshCw, ShieldAlert, SlidersHorizontal, X } from 'lucide-react';
import { useMemo, useRef, useState } from 'react';

import { SecurityEventSheet } from '@/components/SecurityEventSheet';
import { SecuritySeveritySheet, severityBadgeVariant, severityLabel } from '@/components/SecuritySeveritySheet';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Combobox } from '@/components/ui/combobox';
import { DataTable, type DataTableColumnDef } from '@/components/ui/data-table';
import { DateRangePicker } from '@/components/ui/date-picker';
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
    // Kept separate from `eventOpen` so the sheet still has content while it animates closed.
    const [viewingEvent, setViewingEvent] = useState<SecurityEventRow | null>(null);
    const [eventOpen, setEventOpen] = useState(false);
    // Safari does not focus a clicked button, so the opener is recorded rather than read from `activeElement`.
    const eventOpenerRef = useRef<HTMLButtonElement | null>(null);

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
                accessorKey: 'event',
                header: 'Event',
                enableHiding: false,
                meta: { sticky: 'left' },
                cell: ({ row }) => (
                    <button
                        type="button"
                        aria-haspopup="dialog"
                        className="block w-30 cursor-pointer wrap-anywhere rounded-xs text-left font-mono text-xs text-primary underline decoration-muted-foreground/40 underline-offset-4 outline-none hover:decoration-primary focus-visible:ring-[3px] focus-visible:ring-ring/50 sm:w-auto sm:wrap-normal"
                        onClick={(event) => {
                            eventOpenerRef.current = event.currentTarget;
                            setViewingEvent(row.original);
                            setEventOpen(true);
                        }}
                    >
                        {row.original.event}
                    </button>
                ),
            },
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
                cell: ({ row }) => (
                    <Badge variant={severityBadgeVariant(row.original.severity)} className="capitalize">
                        {severityLabel(row.original.severity)}
                    </Badge>
                ),
            },
            {
                id: 'actor',
                header: 'Actor',
                enableSorting: false,
                cell: ({ row }) => {
                    const { actor, context } = row.original;
                    const impersonator = context?.impersonator;

                    return (
                        <div className="min-w-0">
                            {actor ? (
                                <>
                                    <p className="truncate font-medium text-foreground">{actor.name}</p>
                                    <p className="truncate text-xs text-muted-foreground">{actor.email}</p>
                                </>
                            ) : (
                                <span className="text-xs text-muted-foreground">System / Guest</span>
                            )}
                            {impersonator && (
                                <p className="truncate text-xs text-muted-foreground">
                                    via {impersonator.email ?? `user #${impersonator.id}`}
                                </p>
                            )}
                        </div>
                    );
                },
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
                        <span className="block w-max max-w-64 wrap-anywhere font-mono text-xs text-foreground">
                            {row.original.subject}
                        </span>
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
                            tracked exports/imports, and detected attacks.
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

                <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-5">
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
                            <CardTitle className="text-2xl tabular-nums text-foreground">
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
                    <Card className="gap-2 py-4">
                        <CardHeader className="px-4">
                            <CardDescription className="flex items-center gap-1.5">
                                <ShieldAlert aria-hidden="true" className="size-4 shrink-0" />
                                Attacks (24h)
                            </CardDescription>
                            <CardTitle className="text-2xl tabular-nums">{summary.attacks_24h}</CardTitle>
                        </CardHeader>
                    </Card>
                </div>

                <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.25fr)_minmax(0,1.25fr)_minmax(240px,1.5fr)_auto]">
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
                        <Label>Date range</Label>
                        <DateRangePicker
                            value={{ from: filters.from, to: filters.to }}
                            placeholder="Select date range"
                            allowClear
                            onValueChange={({ from, to }) => applyFilters({ from, to })}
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
                    searchPlaceholder="Search by event, severity, subject, IP, request ID, or user..."
                    emptyText="No security events found."
                />
            </div>

            <SecurityEventSheet
                event={viewingEvent}
                open={eventOpen}
                onOpenChange={setEventOpen}
                returnFocusRef={eventOpenerRef}
            />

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
