import { router } from '@inertiajs/react';
import { X } from 'lucide-react';
import { useMemo } from 'react';

import { DetailGrid } from '@/components/DetailGrid';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Combobox } from '@/components/ui/combobox';
import { DataTable, type DataTableColumnDef } from '@/components/ui/data-table';
import { DatePicker } from '@/components/ui/date-picker';
import { Label } from '@/components/ui/label';
import { Separator } from '@/components/ui/separator';
import AppLayout from '@/layouts/AppLayout';
import { formatDate } from '@/lib/utils';
import type { Paginator, SecurityEventFilters, SecurityEventRow, SecurityUserSummary, TableQuery } from '@/types';

interface Props {
    events: Paginator<SecurityEventRow>;
    filters: SecurityEventFilters;
    table: TableQuery;
    event_types: string[];
    users: SecurityUserSummary[];
}

function eventBadgeVariant(event: string): 'destructive' | 'outline' | 'secondary' {
    if (event === 'authz.denied' || event === 'auth.rate_limited' || event === 'export.denied') {
        return 'destructive';
    }
    if (event === 'auth.login_failed') {
        return 'outline';
    }
    return 'secondary';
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

export default function SecurityIndex({ events, filters, table, event_types, users }: Props) {
    const hasFilters = Boolean(filters.event || filters.user || filters.from || filters.to);

    const eventOptions = useMemo(
        () =>
            event_types.map((eventType) => ({
                value: eventType,
                label: eventType,
            })),
        [event_types],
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
                accessorKey: 'event',
                header: 'Event',
                cell: ({ row }) => (
                    <Badge variant={eventBadgeVariant(row.original.event)} className="font-mono text-xs">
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

    return (
        <AppLayout title="Security">
            <div className="flex flex-col gap-6">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">Security</h1>
                    <p className="mt-1 text-sm text-muted-foreground">
                        Audit log of authentication, authorization denials, role changes, and user management events.
                    </p>
                </div>

                <Separator />

                <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-5">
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
                                onClick={() => applyFilters({ event: null, user: null, from: null, to: null })}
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
                    searchPlaceholder="Search by event, subject, IP, or user..."
                    emptyText="No security events found."
                    renderSubComponent={(row) => (
                        <div className="flex flex-col gap-3">
                            <DetailGrid
                                items={[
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
        </AppLayout>
    );
}
