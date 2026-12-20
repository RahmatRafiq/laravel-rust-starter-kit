import { Calendar, ChevronDown, ChevronLeft, ChevronRight, X } from 'lucide-react';
import { useMemo, useState } from 'react';

import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/utils';

type PickerView = 'days' | 'months' | 'years';

const WEEKDAYS = ['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa'];
const YEARS_PER_PAGE = 12;

interface DatePickerProps {
    value?: string;
    onValueChange?: (value: string) => void;
    placeholder?: string;
    allowClear?: boolean;
    disabled?: boolean;
    className?: string;
}

function parseIsoDate(value?: string): Date | null {
    if (!value) {
        return null;
    }

    const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
    if (!match) {
        return null;
    }

    const year = Number(match[1]);
    const month = Number(match[2]);
    const day = Number(match[3]);
    const date = new Date(year, month - 1, day);

    if (date.getFullYear() !== year || date.getMonth() !== month - 1 || date.getDate() !== day) {
        return null;
    }

    return date;
}

function formatIsoDate(date: Date): string {
    const year = String(date.getFullYear()).padStart(4, '0');
    const month = String(date.getMonth() + 1).padStart(2, '0');
    const day = String(date.getDate()).padStart(2, '0');
    return `${year}-${month}-${day}`;
}

function formatDisplayDate(date: Date): string {
    return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' }).format(date);
}

function isSameDay(a: Date, b: Date): boolean {
    return a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate();
}

export function DatePicker({
    value,
    onValueChange,
    placeholder = 'Pick a date',
    allowClear = false,
    disabled = false,
    className,
}: DatePickerProps) {
    const selectedDate = parseIsoDate(value);
    const today = useMemo(() => {
        const now = new Date();
        return new Date(now.getFullYear(), now.getMonth(), now.getDate());
    }, []);

    const [open, setOpen] = useState(false);
    const [view, setView] = useState<PickerView>('days');
    const [viewMonth, setViewMonth] = useState<Date>(() => {
        const initial = selectedDate ?? today;
        return new Date(initial.getFullYear(), initial.getMonth(), 1);
    });

    const viewYear = viewMonth.getFullYear();
    const viewMonthIndex = viewMonth.getMonth();
    const decadeStart = Math.floor(viewYear / YEARS_PER_PAGE) * YEARS_PER_PAGE;

    const shortMonths = useMemo(() => {
        const formatter = new Intl.DateTimeFormat(undefined, { month: 'short' });
        return Array.from({ length: 12 }, (_, index) => formatter.format(new Date(2026, index, 1)));
    }, []);

    const monthLabel = useMemo(
        () => new Intl.DateTimeFormat(undefined, { month: 'long' }).format(viewMonth),
        [viewMonth],
    );

    const years = useMemo(
        () => Array.from({ length: YEARS_PER_PAGE }, (_, index) => decadeStart + index),
        [decadeStart],
    );

    const days = useMemo(() => {
        const firstWeekday = new Date(viewYear, viewMonthIndex, 1).getDay();
        const cells: { date: Date; inMonth: boolean }[] = [];

        for (let index = 0; index < 42; index++) {
            const date = new Date(viewYear, viewMonthIndex, index - firstWeekday + 1);
            cells.push({ date, inMonth: date.getMonth() === viewMonthIndex });
        }

        return cells;
    }, [viewYear, viewMonthIndex]);

    function handleOpenChange(nextOpen: boolean) {
        if (nextOpen) {
            const target = parseIsoDate(value) ?? today;
            setViewMonth(new Date(target.getFullYear(), target.getMonth(), 1));
            setView('days');
        }
        setOpen(nextOpen);
    }

    function selectDate(date: Date) {
        onValueChange?.(formatIsoDate(date));
        setOpen(false);
    }

    function clearDate() {
        onValueChange?.('');
        setOpen(false);
    }

    function shiftPeriod(delta: number) {
        setViewMonth((current) => {
            const next =
                view === 'days'
                    ? new Date(current.getFullYear(), current.getMonth() + delta, 1)
                    : view === 'months'
                      ? new Date(current.getFullYear() + delta, current.getMonth(), 1)
                      : new Date(current.getFullYear() + delta * YEARS_PER_PAGE, current.getMonth(), 1);
            const clampedYear = Math.min(9999, Math.max(1900, next.getFullYear()));
            return clampedYear === next.getFullYear() ? next : new Date(clampedYear, next.getMonth(), 1);
        });
    }

    const prevLabel = view === 'days' ? 'Previous month' : view === 'months' ? 'Previous year' : 'Previous years';
    const nextLabel = view === 'days' ? 'Next month' : view === 'months' ? 'Next year' : 'Next years';

    return (
        <Popover open={open} onOpenChange={handleOpenChange}>
            <div className="relative flex w-full items-center">
                <PopoverTrigger asChild>
                    <Button
                        type="button"
                        variant="outline"
                        disabled={disabled}
                        className={cn(
                            'w-full justify-start gap-2 font-normal',
                            allowClear && selectedDate && 'pr-8',
                            !selectedDate && 'text-muted-foreground',
                            className,
                        )}
                    >
                        <Calendar className="size-4 shrink-0 opacity-60" />
                        <span className="truncate">{selectedDate ? formatDisplayDate(selectedDate) : placeholder}</span>
                    </Button>
                </PopoverTrigger>

                {allowClear && selectedDate && !disabled && (
                    <button
                        type="button"
                        onClick={clearDate}
                        aria-label="Clear date"
                        className="absolute right-2 rounded-xs p-0.5 text-muted-foreground hover:text-foreground"
                    >
                        <X className="size-3.5" />
                    </button>
                )}
            </div>

            <PopoverContent className="w-72 p-3" align="start">
                <div className="flex flex-col gap-3">
                    <div className="flex items-center justify-between gap-1">
                        <Button
                            type="button"
                            variant="outline"
                            size="icon"
                            className="size-7 shrink-0"
                            aria-label={prevLabel}
                            onClick={() => shiftPeriod(-1)}
                        >
                            <ChevronLeft className="size-4" />
                        </Button>

                        {view === 'years' ? (
                            <Button
                                type="button"
                                variant="ghost"
                                size="sm"
                                className="h-7 gap-1 px-2 text-sm font-medium"
                                onClick={() => setView('days')}
                            >
                                {decadeStart}–{decadeStart + YEARS_PER_PAGE - 1}
                                <ChevronDown className="size-3.5 rotate-180 opacity-60" />
                            </Button>
                        ) : (
                            <div className="flex items-center gap-0.5">
                                <Button
                                    type="button"
                                    variant={view === 'months' ? 'secondary' : 'ghost'}
                                    size="sm"
                                    className="h-7 gap-1 px-2 text-sm font-medium"
                                    onClick={() => setView(view === 'months' ? 'days' : 'months')}
                                >
                                    {monthLabel}
                                    <ChevronDown
                                        className={cn(
                                            'size-3.5 opacity-60 transition-transform',
                                            view === 'months' && 'rotate-180',
                                        )}
                                    />
                                </Button>
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="sm"
                                    className="h-7 gap-1 px-2 text-sm font-medium"
                                    onClick={() => setView('years')}
                                >
                                    {viewYear}
                                    <ChevronDown className="size-3.5 opacity-60" />
                                </Button>
                            </div>
                        )}

                        <Button
                            type="button"
                            variant="outline"
                            size="icon"
                            className="size-7 shrink-0"
                            aria-label={nextLabel}
                            onClick={() => shiftPeriod(1)}
                        >
                            <ChevronRight className="size-4" />
                        </Button>
                    </div>

                    {view === 'days' && (
                        <div className="grid grid-cols-7 gap-1 text-center">
                            {WEEKDAYS.map((weekday) => (
                                <div key={weekday} className="text-[11px] font-medium text-muted-foreground">
                                    {weekday}
                                </div>
                            ))}

                            {days.map(({ date, inMonth }) => {
                                const selected = selectedDate !== null && isSameDay(date, selectedDate);
                                const isToday = isSameDay(date, today);

                                return (
                                    <button
                                        key={formatIsoDate(date)}
                                        type="button"
                                        onClick={() => selectDate(date)}
                                        className={cn(
                                            'inline-flex h-8 cursor-pointer items-center justify-center rounded-md text-xs transition-colors',
                                            !inMonth && 'text-muted-foreground/45',
                                            inMonth && 'text-foreground',
                                            isToday && !selected && 'bg-accent font-medium text-accent-foreground',
                                            selected
                                                ? 'bg-primary font-medium text-primary-foreground'
                                                : 'hover:bg-accent hover:text-accent-foreground',
                                        )}
                                    >
                                        {date.getDate()}
                                    </button>
                                );
                            })}
                        </div>
                    )}

                    {view === 'months' && (
                        <div className="grid grid-cols-3 gap-1.5 py-1">
                            {shortMonths.map((label, index) => {
                                const isSelectedMonth =
                                    selectedDate !== null &&
                                    selectedDate.getFullYear() === viewYear &&
                                    selectedDate.getMonth() === index;
                                const isCurrentMonth = today.getFullYear() === viewYear && today.getMonth() === index;

                                return (
                                    <button
                                        key={label}
                                        type="button"
                                        onClick={() => {
                                            setViewMonth(new Date(viewYear, index, 1));
                                            setView('days');
                                        }}
                                        className={cn(
                                            'inline-flex h-9 cursor-pointer items-center justify-center rounded-md text-xs font-medium transition-colors',
                                            isCurrentMonth && !isSelectedMonth && 'bg-accent text-accent-foreground',
                                            isSelectedMonth
                                                ? 'bg-primary text-primary-foreground'
                                                : 'hover:bg-accent hover:text-accent-foreground',
                                        )}
                                    >
                                        {label}
                                    </button>
                                );
                            })}
                        </div>
                    )}

                    {view === 'years' && (
                        <div className="grid grid-cols-3 gap-1.5 py-1">
                            {years.map((year) => {
                                const isSelectedYear = selectedDate !== null && selectedDate.getFullYear() === year;
                                const isCurrentYear = today.getFullYear() === year;

                                return (
                                    <button
                                        key={year}
                                        type="button"
                                        onClick={() => {
                                            setViewMonth(new Date(year, viewMonthIndex, 1));
                                            setView('months');
                                        }}
                                        className={cn(
                                            'inline-flex h-9 cursor-pointer items-center justify-center rounded-md text-xs font-medium transition-colors',
                                            isCurrentYear && !isSelectedYear && 'bg-accent text-accent-foreground',
                                            isSelectedYear
                                                ? 'bg-primary text-primary-foreground'
                                                : 'hover:bg-accent hover:text-accent-foreground',
                                        )}
                                    >
                                        {year}
                                    </button>
                                );
                            })}
                        </div>
                    )}

                    <div className="flex items-center justify-between border-t pt-2">
                        <Button
                            type="button"
                            variant="ghost"
                            size="sm"
                            className="h-7 px-2 text-xs"
                            onClick={() => selectDate(today)}
                        >
                            Today
                        </Button>
                        {allowClear && (
                            <Button
                                type="button"
                                variant="ghost"
                                size="sm"
                                className="h-7 px-2 text-xs text-muted-foreground"
                                disabled={!selectedDate}
                                onClick={clearDate}
                            >
                                Clear
                            </Button>
                        )}
                    </div>
                </div>
            </PopoverContent>
        </Popover>
    );
}

export interface DateRangeValue {
    from: string | null;
    to: string | null;
}

interface DateRangePickerProps {
    value: DateRangeValue;
    onValueChange?: (value: DateRangeValue) => void;
    placeholder?: string;
    allowClear?: boolean;
    disabled?: boolean;
    className?: string;
}

function buildMonthCells(year: number, monthIndex: number): { date: Date; inMonth: boolean }[] {
    const firstWeekday = new Date(year, monthIndex, 1).getDay();
    const cells: { date: Date; inMonth: boolean }[] = [];

    for (let index = 0; index < 42; index++) {
        const date = new Date(year, monthIndex, index - firstWeekday + 1);
        cells.push({ date, inMonth: date.getMonth() === monthIndex });
    }

    return cells;
}

function addMonths(date: Date, delta: number): Date {
    const next = new Date(date.getFullYear(), date.getMonth() + delta, 1);
    const clampedYear = Math.min(9999, Math.max(1900, next.getFullYear()));
    return clampedYear === next.getFullYear() ? next : new Date(clampedYear, next.getMonth(), 1);
}

function compareDays(a: Date, b: Date): number {
    if (a.getFullYear() !== b.getFullYear()) {
        return a.getFullYear() - b.getFullYear();
    }
    if (a.getMonth() !== b.getMonth()) {
        return a.getMonth() - b.getMonth();
    }
    return a.getDate() - b.getDate();
}

function formatRangeTrigger(from: Date | null, to: Date | null, placeholder: string): string {
    if (from && to) {
        return isSameDay(from, to) ? formatDisplayDate(from) : `${formatDisplayDate(from)} – ${formatDisplayDate(to)}`;
    }
    if (from) {
        return `From ${formatDisplayDate(from)}`;
    }
    if (to) {
        return `Until ${formatDisplayDate(to)}`;
    }
    return placeholder;
}

function shiftDays(date: Date, delta: number): Date {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate() + delta);
}

export function DateRangePicker({
    value,
    onValueChange,
    placeholder = 'Select date range',
    allowClear = false,
    disabled = false,
    className,
}: DateRangePickerProps) {
    const appliedFrom = parseIsoDate(value.from ?? undefined);
    const appliedTo = parseIsoDate(value.to ?? undefined);
    const hasValue = Boolean(appliedFrom || appliedTo);

    const today = useMemo(() => {
        const now = new Date();
        return new Date(now.getFullYear(), now.getMonth(), now.getDate());
    }, []);

    const [open, setOpen] = useState(false);
    const [view, setView] = useState<PickerView>('days');
    const [draftFrom, setDraftFrom] = useState<Date | null>(appliedFrom);
    const [draftTo, setDraftTo] = useState<Date | null>(appliedTo);
    const [hoveredDate, setHoveredDate] = useState<Date | null>(null);
    const [viewMonth, setViewMonth] = useState<Date>(() => {
        const initial = appliedFrom ?? appliedTo ?? today;
        return new Date(initial.getFullYear(), initial.getMonth(), 1);
    });

    const viewYear = viewMonth.getFullYear();
    const viewMonthIndex = viewMonth.getMonth();
    const nextMonth = addMonths(viewMonth, 1);
    const decadeStart = Math.floor(viewYear / YEARS_PER_PAGE) * YEARS_PER_PAGE;

    const shortMonths = useMemo(() => {
        const formatter = new Intl.DateTimeFormat(undefined, { month: 'short' });
        return Array.from({ length: 12 }, (_, index) => formatter.format(new Date(2026, index, 1)));
    }, []);

    const monthFormatter = useMemo(() => new Intl.DateTimeFormat(undefined, { month: 'long' }), []);
    const primaryMonthLabel = monthFormatter.format(viewMonth);
    const secondaryMonthLabel = monthFormatter.format(nextMonth);

    const years = useMemo(
        () => Array.from({ length: YEARS_PER_PAGE }, (_, index) => decadeStart + index),
        [decadeStart],
    );

    const presets = useMemo(
        () => [
            { label: 'Today', from: today, to: today },
            { label: 'Last 7 days', from: shiftDays(today, -6), to: today },
            { label: 'Last 30 days', from: shiftDays(today, -29), to: today },
            {
                label: 'This month',
                from: new Date(today.getFullYear(), today.getMonth(), 1),
                to: new Date(today.getFullYear(), today.getMonth() + 1, 0),
            },
        ],
        [today],
    );

    const rangePreview = useMemo<{ start: Date | null; end: Date | null }>(() => {
        if (draftFrom && draftTo) {
            return compareDays(draftFrom, draftTo) <= 0
                ? { start: draftFrom, end: draftTo }
                : { start: draftTo, end: draftFrom };
        }
        if (draftFrom && hoveredDate) {
            return compareDays(draftFrom, hoveredDate) <= 0
                ? { start: draftFrom, end: hoveredDate }
                : { start: hoveredDate, end: draftFrom };
        }
        return { start: draftFrom ?? draftTo, end: draftTo ?? draftFrom };
    }, [draftFrom, draftTo, hoveredDate]);

    function handleOpenChange(nextOpen: boolean) {
        if (nextOpen) {
            const nextFrom = parseIsoDate(value.from ?? undefined);
            const nextTo = parseIsoDate(value.to ?? undefined);
            const anchor = nextFrom ?? nextTo ?? today;
            setDraftFrom(nextFrom);
            setDraftTo(nextTo);
            setHoveredDate(null);
            setViewMonth(new Date(anchor.getFullYear(), anchor.getMonth(), 1));
            setView('days');
        }
        setOpen(nextOpen);
    }

    function commitRange(from: Date | null, to: Date | null) {
        onValueChange?.({
            from: from ? formatIsoDate(from) : null,
            to: to ? formatIsoDate(to) : null,
        });
        setHoveredDate(null);
        setOpen(false);
    }

    function handleDayClick(date: Date) {
        if (!draftFrom || draftTo) {
            setDraftFrom(date);
            setDraftTo(null);
            setHoveredDate(null);
            return;
        }

        const [start, end] = compareDays(draftFrom, date) <= 0 ? [draftFrom, date] : [date, draftFrom];
        setDraftFrom(start);
        setDraftTo(end);
        setHoveredDate(null);
    }

    function selectPreset(from: Date, to: Date) {
        setDraftFrom(from);
        setDraftTo(to);
        setHoveredDate(null);
        setViewMonth(new Date(from.getFullYear(), from.getMonth(), 1));
        setView('days');
    }

    function clearDraft() {
        setDraftFrom(null);
        setDraftTo(null);
        setHoveredDate(null);
    }

    function clearRange() {
        clearDraft();
        commitRange(null, null);
    }

    function shiftPeriod(delta: number) {
        setViewMonth((current) => {
            if (view === 'days') {
                return addMonths(current, delta);
            }
            const yearDelta = view === 'months' ? delta : delta * YEARS_PER_PAGE;
            const nextYear = Math.min(9999, Math.max(1900, current.getFullYear() + yearDelta));
            return new Date(nextYear, current.getMonth(), 1);
        });
    }

    const prevLabel = view === 'days' ? 'Previous month' : view === 'months' ? 'Previous year' : 'Previous years';
    const nextLabel = view === 'days' ? 'Next month' : view === 'months' ? 'Next year' : 'Next years';

    const effectiveDraftTo = draftTo ?? draftFrom;
    const sameFrom =
        (draftFrom === null && appliedFrom === null) ||
        (draftFrom !== null && appliedFrom !== null && isSameDay(draftFrom, appliedFrom));
    const sameTo =
        (effectiveDraftTo === null && appliedTo === null) ||
        (effectiveDraftTo !== null && appliedTo !== null && isSameDay(effectiveDraftTo, appliedTo));
    const hasChanges = !(sameFrom && sameTo);
    const monthsToRender = [
        { year: viewYear, monthIndex: viewMonthIndex, label: primaryMonthLabel, mobileOnlyHidden: false },
        {
            year: nextMonth.getFullYear(),
            monthIndex: nextMonth.getMonth(),
            label: secondaryMonthLabel,
            mobileOnlyHidden: true,
        },
    ];

    return (
        <Popover open={open} onOpenChange={handleOpenChange}>
            <div className="relative flex w-full items-center">
                <PopoverTrigger asChild>
                    <Button
                        type="button"
                        variant="outline"
                        disabled={disabled}
                        className={cn(
                            'w-full justify-start gap-2 font-normal',
                            allowClear && hasValue && 'pr-8',
                            !hasValue && 'text-muted-foreground',
                            className,
                        )}
                    >
                        <Calendar className="size-4 shrink-0 opacity-60" />
                        <span className="truncate">{formatRangeTrigger(appliedFrom, appliedTo, placeholder)}</span>
                    </Button>
                </PopoverTrigger>

                {allowClear && hasValue && !disabled && (
                    <button
                        type="button"
                        onClick={clearRange}
                        aria-label="Clear date range"
                        className="absolute right-2 rounded-xs p-0.5 text-muted-foreground hover:text-foreground"
                    >
                        <X className="size-3.5" />
                    </button>
                )}
            </div>

            <PopoverContent className="w-auto max-w-[calc(100vw-2rem)] p-0" align="start">
                <div className="flex flex-col sm:flex-row">
                    <div className="flex flex-row flex-wrap gap-1 border-b p-2 sm:w-36 sm:flex-col sm:border-r sm:border-b-0 sm:p-3">
                        <p className="hidden px-2 pb-1 text-[11px] font-medium text-muted-foreground sm:block">
                            Quick select
                        </p>
                        {presets.map((preset) => {
                            const active =
                                draftFrom !== null &&
                                draftTo !== null &&
                                isSameDay(draftFrom, preset.from) &&
                                isSameDay(draftTo, preset.to);

                            return (
                                <Button
                                    key={preset.label}
                                    type="button"
                                    variant={active ? 'secondary' : 'ghost'}
                                    size="sm"
                                    className="h-8 justify-start px-2 text-xs font-normal"
                                    onClick={() => selectPreset(preset.from, preset.to)}
                                >
                                    {preset.label}
                                </Button>
                            );
                        })}
                    </div>

                    <div className="flex flex-col">
                        <div className="flex items-center justify-between gap-2 px-3 pt-3 pb-2">
                            <Button
                                type="button"
                                variant="outline"
                                size="icon"
                                className="size-7 shrink-0"
                                aria-label={prevLabel}
                                onClick={() => shiftPeriod(-1)}
                            >
                                <ChevronLeft className="size-4" />
                            </Button>

                            {view === 'years' ? (
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="sm"
                                    className="h-7 gap-1 px-2 text-sm font-medium"
                                    onClick={() => setView('days')}
                                >
                                    {decadeStart}–{decadeStart + YEARS_PER_PAGE - 1}
                                    <ChevronDown className="size-3.5 rotate-180 opacity-60" />
                                </Button>
                            ) : (
                                <div className="flex items-center gap-0.5">
                                    <Button
                                        type="button"
                                        variant={view === 'months' ? 'secondary' : 'ghost'}
                                        size="sm"
                                        className="h-7 gap-1 px-2 text-sm font-medium"
                                        onClick={() => setView(view === 'months' ? 'days' : 'months')}
                                    >
                                        {primaryMonthLabel}
                                        <ChevronDown
                                            className={cn(
                                                'size-3.5 opacity-60 transition-transform',
                                                view === 'months' && 'rotate-180',
                                            )}
                                        />
                                    </Button>
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="sm"
                                        className="h-7 gap-1 px-2 text-sm font-medium"
                                        onClick={() => setView('years')}
                                    >
                                        {viewYear}
                                        <ChevronDown className="size-3.5 opacity-60" />
                                    </Button>
                                </div>
                            )}

                            <Button
                                type="button"
                                variant="outline"
                                size="icon"
                                className="size-7 shrink-0"
                                aria-label={nextLabel}
                                onClick={() => shiftPeriod(1)}
                            >
                                <ChevronRight className="size-4" />
                            </Button>
                        </div>

                        {view === 'days' && (
                            <div
                                className="grid grid-cols-1 gap-4 px-3 pb-3 sm:grid-cols-2"
                                onMouseLeave={() => setHoveredDate(null)}
                            >
                                {monthsToRender.map((month) => {
                                    const cells = buildMonthCells(month.year, month.monthIndex);

                                    return (
                                        <div
                                            key={`${month.year}-${month.monthIndex}`}
                                            className={cn('w-64', month.mobileOnlyHidden && 'hidden sm:block')}
                                        >
                                            <p className="mb-2 text-center text-xs font-medium text-foreground">
                                                {month.label} {month.year}
                                            </p>
                                            <div className="grid grid-cols-7 gap-y-1 text-center">
                                                {WEEKDAYS.map((weekday) => (
                                                    <div
                                                        key={weekday}
                                                        className="text-[11px] font-medium text-muted-foreground"
                                                    >
                                                        {weekday}
                                                    </div>
                                                ))}

                                                {cells.map(({ date, inMonth }) => {
                                                    const isStart =
                                                        inMonth &&
                                                        rangePreview.start !== null &&
                                                        isSameDay(date, rangePreview.start);
                                                    const isEnd =
                                                        inMonth &&
                                                        rangePreview.end !== null &&
                                                        isSameDay(date, rangePreview.end);
                                                    const isSingleCap = isStart && isEnd;
                                                    const isBetween =
                                                        inMonth &&
                                                        rangePreview.start !== null &&
                                                        rangePreview.end !== null &&
                                                        compareDays(date, rangePreview.start) > 0 &&
                                                        compareDays(date, rangePreview.end) < 0;
                                                    const isToday = isSameDay(date, today);

                                                    return (
                                                        <button
                                                            key={formatIsoDate(date)}
                                                            type="button"
                                                            onClick={() => handleDayClick(date)}
                                                            onMouseEnter={() => {
                                                                if (draftFrom && !draftTo) {
                                                                    setHoveredDate(date);
                                                                }
                                                            }}
                                                            className={cn(
                                                                'relative inline-flex h-8 cursor-pointer items-center justify-center text-xs transition-colors',
                                                                !inMonth && 'text-muted-foreground',
                                                                !inMonth && 'opacity-40',
                                                                inMonth &&
                                                                    !isStart &&
                                                                    !isEnd &&
                                                                    !isBetween &&
                                                                    'rounded-md text-foreground hover:bg-accent hover:text-accent-foreground',
                                                                isBetween &&
                                                                    'rounded-none bg-accent text-accent-foreground',
                                                                (isStart || isEnd) &&
                                                                    'bg-primary font-medium text-primary-foreground',
                                                                isSingleCap && 'rounded-md',
                                                                isStart &&
                                                                    !isSingleCap &&
                                                                    'rounded-l-md rounded-r-none',
                                                                isEnd && !isSingleCap && 'rounded-r-md rounded-l-none',
                                                                isToday &&
                                                                    !isStart &&
                                                                    !isEnd &&
                                                                    'font-semibold underline underline-offset-2',
                                                            )}
                                                        >
                                                            {date.getDate()}
                                                        </button>
                                                    );
                                                })}
                                            </div>
                                        </div>
                                    );
                                })}
                            </div>
                        )}

                        {view === 'months' && (
                            <div className="grid w-72 grid-cols-3 gap-1.5 px-3 pb-3 sm:w-80">
                                {shortMonths.map((label, index) => {
                                    const isSelectedMonth =
                                        draftFrom !== null &&
                                        draftFrom.getFullYear() === viewYear &&
                                        draftFrom.getMonth() === index;
                                    const isCurrentMonth =
                                        today.getFullYear() === viewYear && today.getMonth() === index;

                                    return (
                                        <button
                                            key={label}
                                            type="button"
                                            onClick={() => {
                                                setViewMonth(new Date(viewYear, index, 1));
                                                setView('days');
                                            }}
                                            className={cn(
                                                'inline-flex h-9 cursor-pointer items-center justify-center rounded-md text-xs font-medium transition-colors',
                                                isCurrentMonth &&
                                                    !isSelectedMonth &&
                                                    'bg-accent text-accent-foreground',
                                                isSelectedMonth
                                                    ? 'bg-primary text-primary-foreground'
                                                    : 'hover:bg-accent hover:text-accent-foreground',
                                            )}
                                        >
                                            {label}
                                        </button>
                                    );
                                })}
                            </div>
                        )}

                        {view === 'years' && (
                            <div className="grid w-72 grid-cols-3 gap-1.5 px-3 pb-3 sm:w-80">
                                {years.map((year) => {
                                    const isSelectedYear = draftFrom !== null && draftFrom.getFullYear() === year;
                                    const isCurrentYear = today.getFullYear() === year;

                                    return (
                                        <button
                                            key={year}
                                            type="button"
                                            onClick={() => {
                                                setViewMonth(new Date(year, viewMonthIndex, 1));
                                                setView('months');
                                            }}
                                            className={cn(
                                                'inline-flex h-9 cursor-pointer items-center justify-center rounded-md text-xs font-medium transition-colors',
                                                isCurrentYear && !isSelectedYear && 'bg-accent text-accent-foreground',
                                                isSelectedYear
                                                    ? 'bg-primary text-primary-foreground'
                                                    : 'hover:bg-accent hover:text-accent-foreground',
                                            )}
                                        >
                                            {year}
                                        </button>
                                    );
                                })}
                            </div>
                        )}

                        <div className="flex flex-wrap items-center justify-between gap-2 border-t px-3 py-2">
                            <span className="text-xs text-muted-foreground tabular-nums">
                                {draftFrom && draftTo
                                    ? formatRangeTrigger(draftFrom, draftTo, '')
                                    : draftFrom
                                      ? `${formatDisplayDate(draftFrom)} → pick end date`
                                      : 'Pick start and end dates'}
                            </span>

                            <div className="flex items-center gap-1">
                                {allowClear && (
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="sm"
                                        className="h-7 px-2 text-xs text-muted-foreground"
                                        disabled={!draftFrom && !draftTo}
                                        onClick={clearDraft}
                                    >
                                        Clear
                                    </Button>
                                )}
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="sm"
                                    className="h-7 px-2 text-xs"
                                    onClick={() => setOpen(false)}
                                >
                                    Cancel
                                </Button>
                                <Button
                                    type="button"
                                    size="sm"
                                    className="h-7 px-2.5 text-xs"
                                    disabled={!hasChanges}
                                    onClick={() => commitRange(draftFrom, effectiveDraftTo)}
                                >
                                    Apply
                                </Button>
                            </div>
                        </div>
                    </div>
                </div>
            </PopoverContent>
        </Popover>
    );
}
