import {
    type ColumnDef,
    columnFilteringFeature,
    columnVisibilityFeature,
    createExpandedRowModel,
    createFilteredRowModel,
    createPaginatedRowModel,
    createSortedRowModel,
    type ExpandedState,
    filterFn_includesString,
    functionalUpdate,
    globalFilteringFeature,
    type PaginationState,
    type RowData,
    rowExpandingFeature,
    rowPaginationFeature,
    rowSortingFeature,
    type SortingState,
    sortFn_alphanumeric,
    sortFn_text,
    type ColumnVisibilityState,
    tableFeatures,
    useTable,
} from '@tanstack/react-table';
import { router } from '@inertiajs/react';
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
import { Fragment, type ReactNode, useEffect, useMemo, useState } from 'react';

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

export const dataTableFeatures = tableFeatures({
    columnVisibilityFeature,
    columnFilteringFeature,
    globalFilteringFeature,
    filteredRowModel: createFilteredRowModel(),
    filterFns: { includesString: filterFn_includesString },
    rowSortingFeature,
    sortedRowModel: createSortedRowModel(),
    sortFns: { alphanumeric: sortFn_alphanumeric, text: sortFn_text },
    rowExpandingFeature,
    expandedRowModel: createExpandedRowModel(),
    rowPaginationFeature,
    paginatedRowModel: createPaginatedRowModel(),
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

interface DataTableProps<TData extends RowData> {
    data: TData[];
    columns: DataTableColumnDef<TData>[];
    searchPlaceholder?: string;
    emptyText?: string;
    pageSize?: number;
    pageSizeOptions?: number[];
    initialColumnVisibility?: ColumnVisibilityState;
    showColumnToggle?: boolean;
    renderSubComponent?: (row: TData) => ReactNode;
    toolbar?: ReactNode;
    /** Hand paging, sorting, and search to the server; `data` is then the current page only. */
    server?: {
        paginator: Paginator<TData>;
        query: TableQuery;
    };
}

export function DataTable<TData extends RowData>({
    data,
    columns,
    searchPlaceholder = 'Search...',
    emptyText = 'No results found.',
    pageSize = 10,
    pageSizeOptions = [10, 20, 50, 100],
    initialColumnVisibility = {},
    showColumnToggle = true,
    renderSubComponent,
    toolbar,
    server,
}: DataTableProps<TData>) {
    const [globalFilter, setGlobalFilter] = useState(server?.query.search ?? '');
    const [clientSorting, setClientSorting] = useState<SortingState>([]);
    const [expanded, setExpanded] = useState<ExpandedState>({});
    const [columnVisibility, setColumnVisibility] = useState<ColumnVisibilityState>(initialColumnVisibility);
    const [clientPagination, setClientPagination] = useState<PaginationState>({
        pageIndex: 0,
        pageSize,
    });

    const sorting: SortingState = server
        ? server.query.sort
            ? [{ id: server.query.sort, desc: server.query.direction === 'desc' }]
            : []
        : clientSorting;
    const pagination: PaginationState = server
        ? { pageIndex: server.paginator.current_page - 1, pageSize: server.paginator.per_page }
        : clientPagination;

    const visit = (changes: Record<string, string | number | null>) => {
        setExpanded({});
        visitWithQuery(changes);
    };

    const isServer = server !== undefined;
    const serverSearch = server?.query.search ?? '';
    useEffect(() => {
        if (!isServer || globalFilter === serverSearch) {
            return;
        }

        const timeout = setTimeout(() => {
            setExpanded({});
            visitWithQuery({ search: globalFilter, page: null });
        }, 300);

        return () => clearTimeout(timeout);
    }, [isServer, globalFilter, serverSearch]);

    const tableColumns = useMemo<DataTableColumnDef<TData>[]>(() => {
        if (!renderSubComponent) {
            return columns;
        }

        const expandColumn: DataTableColumnDef<TData> = {
            id: 'expand',
            enableHiding: false,
            enableSorting: false,
            enableGlobalFilter: false,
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

    const table = useTable({
        features: dataTableFeatures,
        data,
        columns: tableColumns,
        globalFilterFn: 'includesString',
        getColumnCanGlobalFilter: (column) => column.id !== 'actions' && column.id !== 'expand',
        getRowCanExpand: () => Boolean(renderSubComponent),
        paginateExpandedRows: false,
        manualPagination: isServer,
        manualSorting: isServer,
        manualFiltering: isServer,
        rowCount: server?.paginator.total,
        state: {
            globalFilter,
            sorting,
            expanded,
            columnVisibility,
            pagination,
        },
        onGlobalFilterChange: (updater) => {
            setGlobalFilter(updater);
            if (!isServer) {
                setClientPagination((prev) => ({ ...prev, pageIndex: 0 }));
            }
        },
        onSortingChange: (updater) => {
            const next = functionalUpdate(updater, sorting);
            if (!isServer) {
                setClientSorting(next);
                return;
            }

            const [sort] = next;
            visit({ sort: sort?.id ?? null, direction: sort?.desc ? 'desc' : null, page: null });
        },
        onExpandedChange: setExpanded,
        onColumnVisibilityChange: setColumnVisibility,
        onPaginationChange: (updater) => {
            const next = functionalUpdate(updater, pagination);
            if (!isServer) {
                setClientPagination(next);
                return;
            }

            const resized = next.pageSize !== pagination.pageSize;
            visit({ page: resized || next.pageIndex === 0 ? null : next.pageIndex + 1, per_page: next.pageSize });
        },
    });

    const rows = table.getRowModel().rows;
    const totalRows = server?.paginator.total ?? table.getFilteredRowModel().rows.length;
    const pageCount = Math.max(1, table.getPageCount());
    const currentPage = table.state.pagination.pageIndex + 1;
    const currentPageSize = table.state.pagination.pageSize;
    const rangeStart = totalRows === 0 ? 0 : table.state.pagination.pageIndex * currentPageSize + 1;
    const rangeEnd = totalRows === 0 ? 0 : Math.min(totalRows, rangeStart + rows.length - 1);
    const hideableColumns = table.getAllLeafColumns().filter((column) => column.getCanHide());
    const visibleColumnCount = Math.max(1, table.getVisibleLeafColumns().length);

    return (
        <div className="flex flex-col gap-4">
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="relative w-full sm:w-80">
                    <Search className="pointer-events-none absolute top-2.5 left-3 size-4 text-muted-foreground" />
                    <Input
                        value={globalFilter}
                        onChange={(event) => table.setGlobalFilter(event.target.value)}
                        placeholder={searchPlaceholder}
                        className="pr-8 pl-9"
                    />
                    {globalFilter && (
                        <button
                            type="button"
                            onClick={() => table.setGlobalFilter('')}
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
                                        <TableHead key={header.id}>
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
                                        <TableRow data-state={isExpanded ? 'selected' : undefined}>
                                            {visibleCells.map((cell) => (
                                                <TableCell key={cell.id}>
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
                        Page {currentPage} of {pageCount}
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
