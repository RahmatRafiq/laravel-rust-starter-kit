import type { ReactNode } from 'react';

import { cn } from '@/lib/utils';

export interface DetailGridItem {
    key: string | number;
    title: ReactNode;
    subtitle: ReactNode;
    subtitleClassName?: string;
    titleClassName?: string;
}

interface DetailGridProps {
    items: DetailGridItem[];
    columns?: 3 | 4;
}

export function DetailGrid({ items, columns = 3 }: DetailGridProps) {
    return (
        <div className={cn('grid gap-2 sm:grid-cols-2', columns === 4 ? 'text-xs lg:grid-cols-4' : 'lg:grid-cols-3')}>
            {items.map((item) => (
                <div key={item.key} className="rounded-md border bg-background px-3 py-2">
                    <p className={cn('font-medium text-foreground', item.titleClassName)}>{item.title}</p>
                    <p className={cn('text-xs text-muted-foreground', item.subtitleClassName)}>{item.subtitle}</p>
                </div>
            ))}
        </div>
    );
}
