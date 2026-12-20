import { router } from '@inertiajs/react';
import { RotateCcw } from 'lucide-react';
import { type FormEvent, useMemo, useState } from 'react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Combobox } from '@/components/ui/combobox';
import { Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { cn } from '@/lib/utils';
import type { SecuritySeverity, SecuritySeverityRule } from '@/types';

interface SecuritySeveritySheetProps {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    rules: SecuritySeverityRule[];
    severities: SecuritySeverity[];
}

export function severityLabel(severity: string): string {
    return severity.charAt(0).toUpperCase() + severity.slice(1);
}

export function severityBadgeProps(severity: string): {
    variant: 'destructive' | 'outline' | 'secondary';
    className: string;
} {
    switch (severity) {
        case 'critical':
            return { variant: 'destructive', className: 'capitalize' };
        case 'high':
            return {
                variant: 'outline',
                className:
                    'border-orange-500/40 bg-orange-500/10 text-orange-700 capitalize dark:border-orange-400/40 dark:bg-orange-400/10 dark:text-orange-300',
            };
        case 'warning':
            return {
                variant: 'outline',
                className:
                    'border-amber-500/40 bg-amber-500/10 text-amber-700 capitalize dark:border-amber-400/40 dark:bg-amber-400/10 dark:text-amber-300',
            };
        default:
            return { variant: 'secondary', className: 'capitalize' };
    }
}

function buildDraft(rules: SecuritySeverityRule[]): Record<string, SecuritySeverity> {
    const map: Record<string, SecuritySeverity> = {};
    for (const rule of rules) {
        map[rule.event] = rule.severity;
    }
    return map;
}

function SecuritySeveritySheetBody({
    rules,
    severities,
    onClose,
}: {
    rules: SecuritySeverityRule[];
    severities: SecuritySeverity[];
    onClose: () => void;
}) {
    const [draft, setDraft] = useState<Record<string, SecuritySeverity>>(() => buildDraft(rules));
    const [submitting, setSubmitting] = useState(false);
    const [errorMessage, setErrorMessage] = useState<string | null>(null);

    const severityOptions = useMemo(
        () => severities.map((level) => ({ value: level, label: severityLabel(level) })),
        [severities],
    );

    const hasCustomizedRules = rules.some((rule) => rule.customized);
    const hasChanges = rules.some((rule) => (draft[rule.event] ?? rule.severity) !== rule.severity);

    function handleSave(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        setErrorMessage(null);
        setSubmitting(true);

        const payload = rules.map((rule) => ({
            event: rule.event,
            severity: draft[rule.event] ?? rule.severity,
        }));

        router.put(
            '/security/severities',
            { rules: payload },
            {
                preserveScroll: true,
                onSuccess: () => onClose(),
                onError: (errors) => {
                    const firstError = Object.values(errors)[0];
                    setErrorMessage(firstError ?? 'Failed to update severity rules.');
                },
                onFinish: () => setSubmitting(false),
            },
        );
    }

    function handleReset() {
        setErrorMessage(null);
        setSubmitting(true);

        router.delete('/security/severities', {
            preserveScroll: true,
            onSuccess: () => onClose(),
            onError: (errors) => {
                const firstError = Object.values(errors)[0];
                setErrorMessage(firstError ?? 'Failed to reset severity rules.');
            },
            onFinish: () => setSubmitting(false),
        });
    }

    return (
        <form onSubmit={handleSave} className="flex min-h-0 flex-1 flex-col">
            <div className="flex flex-1 flex-col gap-3 overflow-y-auto px-4 pb-4">
                {errorMessage && (
                    <div className="rounded-md border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive">
                        {errorMessage}
                    </div>
                )}

                <div className="divide-y rounded-lg border">
                    {rules.map((rule) => {
                        const selected = draft[rule.event] ?? rule.severity;
                        const isCustom = selected !== rule.default_severity;
                        const isDirty = selected !== rule.severity;
                        const badge = severityBadgeProps(selected);

                        return (
                            <div
                                key={rule.event}
                                className={cn(
                                    'flex flex-col gap-2 px-3 py-3 sm:flex-row sm:items-center sm:justify-between',
                                    isDirty && 'bg-muted/40',
                                )}
                            >
                                <div className="min-w-0 flex-1">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <span className="truncate font-mono text-xs font-medium text-foreground">
                                            {rule.event}
                                        </span>
                                        {isCustom && (
                                            <Badge variant="outline" className="text-[10px]">
                                                Custom
                                            </Badge>
                                        )}
                                    </div>
                                    <div className="mt-1 flex items-center gap-2 text-xs text-muted-foreground">
                                        <span>Default: {severityLabel(rule.default_severity)}</span>
                                        <Badge variant={badge.variant} className={cn('text-[10px]', badge.className)}>
                                            {severityLabel(selected)}
                                        </Badge>
                                    </div>
                                </div>

                                <div className="w-full sm:w-36">
                                    <Combobox
                                        value={selected}
                                        options={severityOptions}
                                        placeholder="Select level"
                                        searchPlaceholder="Search level..."
                                        disabled={submitting}
                                        onValueChange={(value) => {
                                            if (value) {
                                                setDraft((prev) => ({
                                                    ...prev,
                                                    [rule.event]: value as SecuritySeverity,
                                                }));
                                            }
                                        }}
                                    />
                                </div>
                            </div>
                        );
                    })}
                </div>
            </div>

            <SheetFooter className="border-t sm:flex-row sm:items-center sm:justify-between">
                <Button
                    type="button"
                    variant="outline"
                    disabled={!hasCustomizedRules || submitting}
                    onClick={handleReset}
                >
                    <RotateCcw />
                    Reset defaults
                </Button>
                <div className="flex items-center justify-end gap-2">
                    <Button type="button" variant="ghost" disabled={submitting} onClick={onClose}>
                        Cancel
                    </Button>
                    <Button type="submit" disabled={!hasChanges || submitting}>
                        {submitting ? 'Saving...' : 'Save changes'}
                    </Button>
                </div>
            </SheetFooter>
        </form>
    );
}

export function SecuritySeveritySheet({ open, onOpenChange, rules, severities }: SecuritySeveritySheetProps) {
    const rulesKey = useMemo(() => rules.map((rule) => `${rule.event}:${rule.severity}`).join('|'), [rules]);

    return (
        <Sheet open={open} onOpenChange={onOpenChange}>
            <SheetContent className="sm:max-w-xl">
                <SheetHeader>
                    <SheetTitle>Severity settings</SheetTitle>
                    <SheetDescription>
                        Customize the severity level assigned to newly recorded security events. Existing audit entries
                        keep the severity recorded at the time they occurred.
                    </SheetDescription>
                </SheetHeader>

                {open && (
                    <SecuritySeveritySheetBody
                        key={rulesKey}
                        rules={rules}
                        severities={severities}
                        onClose={() => onOpenChange(false)}
                    />
                )}
            </SheetContent>
        </Sheet>
    );
}
