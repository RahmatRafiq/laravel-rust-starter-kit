import { Check, type LucideIcon, Monitor, Moon, Sun } from 'lucide-react';

import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { type Appearance, useAppearance } from '@/hooks/use-appearance';
import { cn } from '@/lib/utils';

const APPEARANCE_OPTIONS: { value: Appearance; label: string; icon: LucideIcon }[] = [
    { value: 'light', label: 'Light', icon: Sun },
    { value: 'dark', label: 'Dark', icon: Moon },
    { value: 'system', label: 'System', icon: Monitor },
];

export function AppearanceTabs({ className }: { className?: string }) {
    const { appearance, updateAppearance } = useAppearance();

    return (
        <div className={cn('inline-flex gap-1 rounded-lg bg-muted p-1', className)}>
            {APPEARANCE_OPTIONS.map(({ value, label, icon: Icon }) => {
                const active = appearance === value;

                return (
                    <button
                        key={value}
                        type="button"
                        onClick={() => updateAppearance(value)}
                        className={cn(
                            'inline-flex cursor-pointer items-center gap-1.5 rounded-md px-3 py-1.5 text-sm font-medium transition-colors',
                            active
                                ? 'bg-background text-foreground shadow-xs'
                                : 'text-muted-foreground hover:text-foreground',
                        )}
                    >
                        <Icon className="size-4" />
                        <span>{label}</span>
                    </button>
                );
            })}
        </div>
    );
}

export function AppearanceToggle({ align = 'end' }: { align?: 'start' | 'end' }) {
    const { appearance, updateAppearance } = useAppearance();
    const current = APPEARANCE_OPTIONS.find((option) => option.value === appearance) ?? APPEARANCE_OPTIONS[2];
    const CurrentIcon = current.icon;

    return (
        <DropdownMenu>
            <DropdownMenuTrigger asChild>
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    className="size-8 text-muted-foreground"
                    aria-label="Toggle theme"
                    title={`Theme: ${current.label}`}
                >
                    <CurrentIcon className="size-4" />
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align={align} className="w-36">
                {APPEARANCE_OPTIONS.map(({ value, label, icon: Icon }) => (
                    <DropdownMenuItem key={value} onClick={() => updateAppearance(value)}>
                        <Icon className="size-4" />
                        <span className="flex-1">{label}</span>
                        {appearance === value && <Check className="size-4" />}
                    </DropdownMenuItem>
                ))}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
