import { Check, ChevronsUpDown, Loader2, Plus } from 'lucide-react';
import { useState } from 'react';

import { Button } from '@/components/ui/button';
import {
    Command,
    CommandEmpty,
    CommandGroup,
    CommandInput,
    CommandItem,
    CommandList,
    CommandSeparator,
} from '@/components/ui/command';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/utils';

export interface ComboboxOption {
    value: string;
    label: string;
    disabled?: boolean;
}

interface ComboboxProps {
    options: ComboboxOption[];
    value?: string;
    defaultValue?: string;
    onValueChange?: (value: string) => void;
    onSearchChange?: (search: string) => void;
    /** Persists a new option; the parent refreshes `options` (e.g. via an Inertia reload) to show it. */
    onCreate?: (label: string) => Promise<void> | void;
    createLabel?: (query: string) => string;
    name?: string;
    placeholder?: string;
    searchPlaceholder?: string;
    emptyText?: string;
    disabled?: boolean;
    allowClear?: boolean;
    className?: string;
}

export function Combobox({
    options,
    value,
    defaultValue = '',
    onValueChange,
    onSearchChange,
    onCreate,
    createLabel = (query) => `Create "${query}"`,
    name,
    placeholder = 'Select an option...',
    searchPlaceholder = 'Search...',
    emptyText = 'No results found.',
    disabled = false,
    allowClear = false,
    className,
}: ComboboxProps) {
    const [open, setOpen] = useState(false);
    const [search, setSearch] = useState('');
    const [creating, setCreating] = useState(false);
    const [internalValue, setInternalValue] = useState(defaultValue);

    const currentValue = value !== undefined ? value : internalValue;
    const selectedOption = options.find((option) => option.value === currentValue);
    const trimmedSearch = search.trim();
    const hasExactMatch = options.some((option) => option.label.toLowerCase() === trimmedSearch.toLowerCase());
    const canCreate = Boolean(onCreate && trimmedSearch.length > 0 && !hasExactMatch);

    function updateValue(nextValue: string) {
        if (value === undefined) {
            setInternalValue(nextValue);
        }
        onValueChange?.(nextValue);
    }

    function handleSelect(optionValue: string) {
        const nextValue = allowClear && optionValue === currentValue ? '' : optionValue;
        updateValue(nextValue);
        setSearch('');
        setOpen(false);
    }

    async function handleCreate() {
        if (!onCreate || !trimmedSearch || creating) {
            return;
        }

        setCreating(true);
        try {
            await onCreate(trimmedSearch);
            setSearch('');
            setOpen(false);
        } finally {
            setCreating(false);
        }
    }

    return (
        <>
            {name && <input type="hidden" name={name} value={currentValue} />}

            <Popover open={open} onOpenChange={setOpen}>
                <PopoverTrigger asChild>
                    <Button
                        type="button"
                        variant="outline"
                        role="combobox"
                        aria-expanded={open}
                        disabled={disabled}
                        className={cn(
                            'w-full justify-between font-normal',
                            !selectedOption && 'text-muted-foreground',
                            className,
                        )}
                    >
                        <span className="truncate">{selectedOption ? selectedOption.label : placeholder}</span>
                        <ChevronsUpDown className="size-4 shrink-0 opacity-50" />
                    </Button>
                </PopoverTrigger>

                <PopoverContent className="w-(--radix-popover-trigger-width) p-0" align="start">
                    <Command>
                        <CommandInput
                            placeholder={searchPlaceholder}
                            value={search}
                            onValueChange={(next) => {
                                setSearch(next);
                                onSearchChange?.(next);
                            }}
                        />
                        <CommandList>
                            {!canCreate && <CommandEmpty>{emptyText}</CommandEmpty>}

                            <CommandGroup>
                                {options.map((option) => (
                                    <CommandItem
                                        key={option.value}
                                        value={option.label}
                                        disabled={option.disabled}
                                        onSelect={() => handleSelect(option.value)}
                                    >
                                        <Check
                                            className={cn(
                                                'size-4',
                                                currentValue === option.value ? 'opacity-100' : 'opacity-0',
                                            )}
                                        />
                                        <span className="truncate">{option.label}</span>
                                    </CommandItem>
                                ))}
                            </CommandGroup>

                            {canCreate && (
                                <>
                                    {options.length > 0 && <CommandSeparator />}
                                    <CommandGroup forceMount>
                                        <CommandItem
                                            forceMount
                                            value={`__create__:${trimmedSearch}`}
                                            disabled={creating}
                                            onSelect={() => {
                                                void handleCreate();
                                            }}
                                        >
                                            {creating ? (
                                                <Loader2 className="size-4 animate-spin" />
                                            ) : (
                                                <Plus className="size-4" />
                                            )}
                                            <span className="truncate">{createLabel(trimmedSearch)}</span>
                                        </CommandItem>
                                    </CommandGroup>
                                </>
                            )}
                        </CommandList>
                    </Command>
                </PopoverContent>
            </Popover>
        </>
    );
}
