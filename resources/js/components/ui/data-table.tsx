import { router } from '@inertiajs/react';
import {
    type ColumnDef,
    type ColumnVisibilityState,
    columnVisibilityFeature,
    createExpandedRowModel,
    type ExpandedState,
    functionalUpdate,
    type PaginationState,
    type RowData,
    metaHelper,
    rowExpandingFeature,
    rowPaginationFeature,
    rowSortingFeature,
    type SortingState,
    tableFeatures,
    useTable,
} from '@tanstack/react-table';
import {
    ArrowDown,
    ArrowUp,
    ArrowUpDown,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    ChevronsLeft,
    ChevronsRight,
    Search,
    SlidersHorizontal,
    X,
} from 'lucide-react';
import { Fragment, type ReactNode, useCallback, useEffect, useMemo, useState } from 'react';

import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuCheckboxItem,
    DropdownMenuContent,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import type { Paginator, TableQuery } from '@/types';

// The server owns searching, sorting, and paging; the table only renders the current page.
export const dataTableFeatures = tableFeatures({
    columnVisibilityFeature,
    rowSortingFeature,
    rowExpandingFeature,
    expandedRowModel: createExpandedRowModel(),
    rowPaginationFeature,
    columnMeta: metaHelper<{ sticky?: 'left' }>(),
});

function visitWithQuery(changes: Record<string, string | number | null>) {
    const url = new URL(window.location.href);
    for (const [key, value] of Object.entries(changes)) {
        if (value === null || value === '') {
            url.searchParams.delete(key);
        } else {
            url.searchParams.set(key, String(value));
        }
    }

    router.get(url.pathname + url.search, {}, { preserveState: true, preserveScroll: true, replace: true });
}

export type DataTableColumnDef<TData extends RowData> = ColumnDef<typeof dataTableFeatures, TData>;

// A pinned cell hides what scrolls under it, so it needs opaque equivalents of the translucent row tints.
const stickyHeadClass =
    'sticky left-0 z-10 bg-[color-mix(in_oklab,var(--muted)_40%,var(--card))] shadow-[inset_-1px_0_0_var(--border)]';
const stickyCellClass =
    'sticky left-0 z-10 bg-card shadow-[inset_-1px_0_0_var(--border)] transition-colors group-hover/row:bg-[color-mix(in_oklab,var(--muted)_50%,var(--card))] group-data-[state=selected]/row:bg-muted';

interface DataTableProps<TData extends RowData> {
    paginator: Paginator<TData>;
    query: TableQuery;
    columns: DataTableColumnDef<TData>[];
    searchPlaceholder?: string;
    emptyText?: string;
    pageSizeOptions?: number[];
    initialColumnVisibility?: ColumnVisibilityState;
    showColumnToggle?: boolean;
    getRowId?: (row: TData, index: number) => string;
    renderSubComponent?: (row: TData) => ReactNode;
    toolbar?: ReactNode;
}

export function DataTable<TData extends RowData>({
    paginator,
    query,
    columns,
    searchPlaceholder = 'Search...',
    emptyText = 'No results found.',
    pageSizeOptions = [10, 20, 50, 100],
    initialColumnVisibility = {},
    showColumnToggle = true,
    getRowId,
    renderSubComponent,
    toolbar,
}: DataTableProps<TData>) {
    const appliedSearch = query.search ?? '';
    const [search, setSearch] = useState(appliedSearch);
    const [syncedSearch, setSyncedSearch] = useState(appliedSearch);
    const [expanded, setExpanded] = useState<ExpandedState>({});
    const [columnVisibility, setColumnVisibility] = useState<ColumnVisibilityState>(initialColumnVisibility);

    if (appliedSearch !== syncedSearch) {
        setSyncedSearch(appliedSearch);
        setSearch(appliedSearch);
    }

    const sorting: SortingState = query.sort ? [{ id: query.sort, desc: query.direction === 'desc' }] : [];
    const pagination: PaginationState = { pageIndex: paginator.current_page - 1, pageSize: paginator.per_page };

    const visit = (changes: Record<string, string | number | null>) => {
        setExpanded({});
        visitWithQuery(changes);
    };

    useEffect(() => {
        if (search === appliedSearch) {
            return;
        }

        const timeout = setTimeout(() => {
            setExpanded({});
            visitWithQuery({ search, page: null });
        }, 300);

        return () => clearTimeout(timeout);
    }, [search, appliedSearch]);

    const tableColumns = useMemo<DataTableColumnDef<TData>[]>(() => {
        if (!renderSubComponent) {
            return columns;
        }

        const expandColumn: DataTableColumnDef<TData> = {
            id: 'expand',
            enableHiding: false,
            enableSorting: false,
            header: ({ table }) => (
                <button
                    type="button"
                    onClick={table.getToggleAllRowsExpandedHandler()}
                    className="inline-flex size-7 cursor-pointer items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-accent-foreground"
                    aria-label={table.getIsAllRowsExpanded() ? 'Collapse all rows' : 'Expand all rows'}
                    title={table.getIsAllRowsExpanded() ? 'Collapse all' : 'Expand all'}
                >
                    {table.getIsAllRowsExpanded() ? (
                        <ChevronDown className="size-4" />
                    ) : (
                        <ChevronRight className="size-4" />
                    )}
                </button>
            ),
            cell: ({ row }) =>
                row.getCanExpand() ? (
                    <button
                        type="button"
                        onClick={row.getToggleExpandedHandler()}
                        className="inline-flex size-7 cursor-pointer items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-accent-foreground"
                        aria-label={row.getIsExpanded() ? 'Collapse row details' : 'Expand row details'}
                        aria-expanded={row.getIsExpanded()}
                    >
                        {row.getIsExpanded() ? <ChevronDown className="size-4" /> : <ChevronRight className="size-4" />}
                    </button>
                ) : null,
        };

        return [expandColumn, ...columns];
    }, [columns, renderSubComponent]);

    const resolveRowId = useCallback(
        (row: TData, index: number) => {
            if (getRowId) {
                return getRowId(row, index);
            }
            if (row && typeof row === 'object' && 'id' in row) {
                const id = (row as { id?: unknown }).id;
                if (typeof id === 'string' || typeof id === 'number') {
                    return String(id);
                }
            }
            return String(index);
        },
        [getRowId],
    );

    const table = useTable({
        features: dataTableFeatures,
        data: paginator.data,
        columns: tableColumns,
        getRowId: resolveRowId,
        getRowCanExpand: () => Boolean(renderSubComponent),
        manualPagination: true,
        manualSorting: true,
        rowCount: paginator.total,
        state: {
            sorting,
            expanded,
            columnVisibility,
            pagination,
        },
        onSortingChange: (updater) => {
            const [sort] = functionalUpdate(updater, sorting);
            visit({ sort: sort?.id ?? null, direction: sort?.desc ? 'desc' : null, page: null });
        },
        onExpandedChange: setExpanded,
        onColumnVisibilityChange: setColumnVisibility,
        onPaginationChange: (updater) => {
            const next = functionalUpdate(updater, pagination);
            const resized = next.pageSize !== pagination.pageSize;
            visit({ page: resized || next.pageIndex === 0 ? null : next.pageIndex + 1, per_page: next.pageSize });
        },
    });

    const rows = table.getRowModel().rows;
    const totalRows = paginator.total;
    const pageCount = Math.max(1, table.getPageCount());
    const currentPage = table.state.pagination.pageIndex + 1;
    const displayPage = Math.min(currentPage, pageCount);
    const currentPageSize = table.state.pagination.pageSize;
    const rangeStart = rows.length === 0 ? 0 : table.state.pagination.pageIndex * currentPageSize + 1;
    const rangeEnd = rows.length === 0 ? 0 : Math.min(totalRows, rangeStart + rows.length - 1);
    const hideableColumns = table.getAllLeafColumns().filter((column) => column.getCanHide());
    const visibleColumnCount = Math.max(1, table.getVisibleLeafColumns().length);

    useEffect(() => {
        if (totalRows > 0 && rows.length === 0 && currentPage > pageCount) {
            visitWithQuery({ page: pageCount === 1 ? null : pageCount });
        }
    }, [totalRows, rows.length, currentPage, pageCount]);

    return (
        <div className="flex flex-col gap-4">
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="relative w-full sm:w-80">
                    <Search className="pointer-events-none absolute top-2.5 left-3 size-4 text-muted-foreground" />
                    <Input
                        value={search}
                        onChange={(event) => setSearch(event.target.value)}
                        placeholder={searchPlaceholder}
                        className="pr-8 pl-9"
                    />
                    {search && (
                        <button
                            type="button"
                            onClick={() => setSearch('')}
                            className="absolute top-2 right-2 rounded-xs p-0.5 text-muted-foreground hover:text-foreground"
                            aria-label="Clear search"
                        >
                            <X className="size-4" />
                        </button>
                    )}
                </div>

                <div className="flex flex-wrap items-center gap-2">
                    {showColumnToggle && hideableColumns.length > 0 && (
                        <DropdownMenu>
                            <DropdownMenuTrigger asChild>
                                <Button type="button" variant="outline" size="sm">
                                    <SlidersHorizontal />
                                    Columns
                                </Button>
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="end" className="w-44">
                                {hideableColumns.map((column) => (
                                    <DropdownMenuCheckboxItem
                                        key={column.id}
                                        className="capitalize"
                                        checked={column.getIsVisible()}
                                        onCheckedChange={(checked) => column.toggleVisibility(Boolean(checked))}
                                    >
                                        {typeof column.columnDef.header === 'string' &&
                                        column.columnDef.header.trim() !== ''
                                            ? column.columnDef.header
                                            : column.id}
                                    </DropdownMenuCheckboxItem>
                                ))}
                            </DropdownMenuContent>
                        </DropdownMenu>
                    )}

                    {toolbar}
                </div>
            </div>

            <div className="overflow-hidden rounded-lg border bg-card text-card-foreground">
                <Table>
                    <TableHeader className="bg-muted/40">
                        {table.getHeaderGroups().map((headerGroup) => (
                            <TableRow key={headerGroup.id} className="hover:bg-transparent">
                                {headerGroup.headers.map((header) => {
                                    const canSort = header.column.getCanSort();
                                    const sorted = header.column.getIsSorted();

                                    return (
                                        <TableHead
                                            key={header.id}
                                            className={
                                                header.column.columnDef.meta?.sticky ? stickyHeadClass : undefined
                                            }
                                        >
                                            {header.isPlaceholder ? null : canSort ? (
                                                <button
                                                    type="button"
                                                    onClick={header.column.getToggleSortingHandler()}
                                                    className="inline-flex cursor-pointer items-center gap-1.5 font-medium text-foreground hover:text-foreground/80"
                                                >
                                                    <table.FlexRender header={header} />
                                                    {sorted === 'asc' ? (
                                                        <ArrowUp className="size-3.5" />
                                                    ) : sorted === 'desc' ? (
                                                        <ArrowDown className="size-3.5" />
                                                    ) : (
                                                        <ArrowUpDown className="size-3.5 opacity-40" />
                                                    )}
                                                </button>
                                            ) : (
                                                <table.FlexRender header={header} />
                                            )}
                                        </TableHead>
                                    );
                                })}
                            </TableRow>
                        ))}
                    </TableHeader>

                    <TableBody>
                        {rows.length > 0 ? (
                            rows.map((row) => {
                                const visibleCells = row.getVisibleCells();
                                const isExpanded = renderSubComponent && row.getIsExpanded();

                                return (
                                    <Fragment key={row.id}>
                                        <TableRow
                                            className="group/row"
                                            data-state={isExpanded ? 'selected' : undefined}
                                        >
                                            {visibleCells.map((cell) => (
                                                <TableCell
                                                    key={cell.id}
                                                    className={
                                                        cell.column.columnDef.meta?.sticky ? stickyCellClass : undefined
                                                    }
                                                >
                                                    <table.FlexRender cell={cell} />
                                                </TableCell>
                                            ))}
                                        </TableRow>

                                        {isExpanded && (
                                            <TableRow className="bg-muted/25 hover:bg-muted/25">
                                                <TableCell colSpan={visibleCells.length} className="p-4">
                                                    {renderSubComponent(row.original)}
                                                </TableCell>
                                            </TableRow>
                                        )}
                                    </Fragment>
                                );
                            })
                        ) : (
                            <TableRow className="hover:bg-transparent">
                                <TableCell
                                    colSpan={visibleColumnCount}
                                    className="h-24 text-center text-muted-foreground"
                                >
                                    {emptyText}
                                </TableCell>
                            </TableRow>
                        )}
                    </TableBody>
                </Table>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-4 text-sm text-muted-foreground">
                <p>
                    Showing {rangeStart}–{rangeEnd} of {totalRows} {totalRows === 1 ? 'record' : 'records'}
                </p>

                <div className="flex flex-wrap items-center gap-4">
                    <div className="flex items-center gap-2">
                        <span>Rows</span>
                        <DropdownMenu>
                            <DropdownMenuTrigger asChild>
                                <Button type="button" variant="outline" size="sm" aria-label="Rows per page">
                                    {currentPageSize}
                                    <ChevronDown />
                                </Button>
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="end" className="min-w-20">
                                {pageSizeOptions.map((size) => (
                                    <DropdownMenuCheckboxItem
                                        key={size}
                                        checked={size === currentPageSize}
                                        onCheckedChange={() => table.setPageSize(size)}
                                    >
                                        {size}
                                    </DropdownMenuCheckboxItem>
                                ))}
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </div>

                    <span>
                        Page {displayPage} of {pageCount}
                    </span>

                    <div className="flex items-center gap-1">
                        <Button
                            type="button"
                            variant="outline"
                            size="icon"
                            className="size-8"
                            onClick={() => table.firstPage()}
                            disabled={!table.getCanPreviousPage()}
                            aria-label="First page"
                        >
                            <ChevronsLeft className="size-4" />
                        </Button>
                        <Button
                            type="button"
                            variant="outline"
                            size="icon"
                            className="size-8"
                            onClick={() => table.previousPage()}
                            disabled={!table.getCanPreviousPage()}
                            aria-label="Previous page"
                        >
                            <ChevronLeft className="size-4" />
                        </Button>
                        <Button
                            type="button"
                            variant="outline"
                            size="icon"
                            className="size-8"
                            onClick={() => table.nextPage()}
                            disabled={!table.getCanNextPage()}
                            aria-label="Next page"
                        >
                            <ChevronRight className="size-4" />
                        </Button>
                        <Button
                            type="button"
                            variant="outline"
                            size="icon"
                            className="size-8"
                            onClick={() => table.lastPage()}
                            disabled={!table.getCanNextPage()}
                            aria-label="Last page"
                        >
                            <ChevronsRight className="size-4" />
                        </Button>
                    </div>
                </div>
            </div>
        </div>
    );
}
