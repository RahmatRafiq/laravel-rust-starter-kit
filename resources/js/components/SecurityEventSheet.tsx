import { Copy } from 'lucide-react';
import type { ReactNode, RefObject } from 'react';
import { toast } from 'sonner';

import { severityBadgeVariant, severityLabel } from '@/components/SecuritySeveritySheet';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { cn, formatDate } from '@/lib/utils';
import type { SecurityEventRow, SecurityUserSummary } from '@/types';

function Section({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="flex flex-col gap-3 border-t pt-4 first:border-t-0 first:pt-2">
            <h3 className="text-xs font-semibold tracking-wide text-muted-foreground uppercase">{title}</h3>
            {children}
        </section>
    );
}

function Field({ label, mono = false, children }: { label: string; mono?: boolean; children: ReactNode }) {
    return (
        <div className="min-w-0">
            <dt className="text-xs text-muted-foreground">{label}</dt>
            <dd className={cn('mt-0.5 text-sm break-all text-foreground', mono && 'font-mono text-xs')}>
                {children ?? '—'}
            </dd>
        </div>
    );
}

function UserValue({ user }: { user: SecurityUserSummary }) {
    return (
        <>
            <span className="block font-medium">{user.name}</span>
            <span className="block text-muted-foreground">{user.email}</span>
        </>
    );
}

const scrollableBlockClass =
    'rounded-md border bg-muted font-mono text-xs outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50';

function MetadataValue({ name, value }: { name: string; value: unknown }) {
    if (value !== null && typeof value === 'object') {
        return (
            <pre
                role="region"
                aria-label={`${name} JSON`}
                tabIndex={0}
                className={cn(scrollableBlockClass, 'overflow-x-auto p-2 break-normal')}
            >
                {JSON.stringify(value, null, 2)}
            </pre>
        );
    }

    return value === null ? '—' : String(value as string | number | boolean);
}

function Summary({ event }: { event: SecurityEventRow }) {
    const { context } = event;
    const impersonator = context?.impersonator;
    const metadata = Object.entries(event.metadata ?? {});
    const route = [context?.method, context?.route].filter(Boolean).join(' ');

    return (
        <div className="flex flex-col gap-4">
            <Section title="Who">
                <dl className="flex flex-col gap-3">
                    <Field label="Actor">
                        {event.actor ? <UserValue user={event.actor} /> : 'System / Guest'}
                        {impersonator && (
                            <span className="mt-1 block break-words text-muted-foreground [word-break:normal]">
                                Performed via impersonation by {impersonator.email ?? `user #${impersonator.id}`}
                            </span>
                        )}
                    </Field>
                    <Field label="Target">{event.target_user && <UserValue user={event.target_user} />}</Field>
                </dl>
            </Section>

            <Section title="What">
                <dl className="flex flex-col gap-3">
                    <Field label="Event" mono>
                        {event.event}
                    </Field>
                    <Field label="Severity">{severityLabel(event.severity)}</Field>
                    <Field label="Subject" mono>
                        {event.subject}
                    </Field>
                </dl>
            </Section>

            <Section title="Where">
                <dl className="flex flex-col gap-3">
                    <Field label="IP address" mono>
                        {event.ip}
                    </Field>
                    <Field label="User agent" mono>
                        {event.user_agent}
                    </Field>
                    <Field label="Route" mono>
                        {route || null}
                    </Field>
                    <Field label="Request ID" mono>
                        {context?.request_id}
                    </Field>
                </dl>
            </Section>

            <Section title="Details">
                {metadata.length > 0 ? (
                    <dl className="flex flex-col gap-3">
                        {metadata.map(([key, value]) => (
                            <Field key={key} label={key}>
                                <MetadataValue name={key} value={value} />
                            </Field>
                        ))}
                    </dl>
                ) : (
                    <p className="text-sm text-muted-foreground">No additional details</p>
                )}
            </Section>
        </div>
    );
}

function Raw({ event }: { event: SecurityEventRow }) {
    const json = JSON.stringify(event, null, 2);

    async function handleCopy() {
        try {
            await navigator.clipboard.writeText(json);
            toast.success('Copied to clipboard');
        } catch {
            toast.error('Could not copy');
        }
    }

    return (
        <div className="flex h-full flex-col gap-3">
            <Button type="button" variant="outline" size="sm" className="self-end" onClick={handleCopy}>
                <Copy />
                Copy
            </Button>
            <pre
                role="region"
                aria-label="Raw event JSON"
                tabIndex={0}
                className={cn(scrollableBlockClass, 'min-h-0 flex-1 overflow-auto p-3')}
            >
                {json}
            </pre>
        </div>
    );
}

export function SecurityEventSheet({
    event,
    open,
    onOpenChange,
    returnFocusRef,
}: {
    event: SecurityEventRow | null;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    returnFocusRef: RefObject<HTMLElement | null>;
}) {
    return (
        <Sheet open={open} onOpenChange={onOpenChange}>
            {event && (
                <SheetContent
                    className="w-full sm:max-w-xl"
                    // Radix only restores focus to a `SheetTrigger`, and this sheet is opened from table rows.
                    onCloseAutoFocus={(closeEvent) => {
                        closeEvent.preventDefault();
                        returnFocusRef.current?.focus();
                    }}
                >
                    <SheetHeader>
                        <SheetTitle className="pr-8 font-mono text-base break-all">{event.event}</SheetTitle>
                        <div className="flex flex-wrap items-center gap-2">
                            <Badge variant={severityBadgeVariant(event.severity)}>
                                {severityLabel(event.severity)}
                            </Badge>
                            <SheetDescription>{formatDate(event.created_at, { withTime: true })}</SheetDescription>
                        </div>
                    </SheetHeader>

                    <Tabs defaultValue="summary" className="min-h-0 flex-1 gap-3">
                        <TabsList className="mx-4">
                            <TabsTrigger value="summary">Summary</TabsTrigger>
                            <TabsTrigger value="raw">Raw</TabsTrigger>
                        </TabsList>
                        <TabsContent value="summary" className="min-h-0 overflow-y-auto px-4 pb-4">
                            <Summary event={event} />
                        </TabsContent>
                        <TabsContent value="raw" className="min-h-0 px-4 pb-4">
                            <Raw event={event} />
                        </TabsContent>
                    </Tabs>
                </SheetContent>
            )}
        </Sheet>
    );
}
