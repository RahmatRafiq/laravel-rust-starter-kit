import { router } from '@inertiajs/react';
import { Upload } from 'lucide-react';
import { type FormEvent, useRef, useState } from 'react';

import { InputError } from '@/components/InputError';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import type { ImportReport } from '@/types';

interface CsvImportDialogProps {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    title: string;
    description: string;
    action: string;
    sampleCsv: string;
}

function readImportReport(flash: unknown): ImportReport | null {
    if (!flash || typeof flash !== 'object') {
        return null;
    }

    const candidate = (flash as Record<string, unknown>).import_report;
    if (!candidate || typeof candidate !== 'object') {
        return null;
    }

    return candidate as ImportReport;
}

export function CsvImportDialog({ open, onOpenChange, title, description, action, sampleCsv }: CsvImportDialogProps) {
    const [file, setFile] = useState<File | null>(null);
    const [fileError, setFileError] = useState<string | null>(null);
    const [submitting, setSubmitting] = useState(false);
    const [report, setReport] = useState<ImportReport | null>(null);
    const fileInputRef = useRef<HTMLInputElement>(null);

    function resetFileInput() {
        setFile(null);
        if (fileInputRef.current) {
            fileInputRef.current.value = '';
        }
    }

    function handleOpenChange(nextOpen: boolean) {
        if (!nextOpen) {
            resetFileInput();
            setFileError(null);
            setReport(null);
        }
        onOpenChange(nextOpen);
    }

    function handleSubmit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        if (!file) {
            setFileError('Please select a CSV file.');
            return;
        }

        setFileError(null);
        setReport(null);
        setSubmitting(true);

        router.post(
            action,
            { file },
            {
                forceFormData: true,
                preserveState: true,
                preserveScroll: true,
                onSuccess: (page) => {
                    const nextReport = readImportReport(page.flash);
                    setReport(nextReport);
                    resetFileInput();
                },
                onError: (errors) => {
                    setFileError(errors.file ?? 'Failed to import CSV.');
                },
                onFinish: () => setSubmitting(false),
            },
        );
    }

    return (
        <Sheet open={open} onOpenChange={handleOpenChange}>
            <SheetContent className="sm:max-w-lg">
                <SheetHeader>
                    <SheetTitle>{title}</SheetTitle>
                    <SheetDescription>{description}</SheetDescription>
                </SheetHeader>

                <form onSubmit={handleSubmit} className="flex flex-1 flex-col gap-5 overflow-y-auto px-4">
                    <div className="flex flex-col gap-2">
                        <Label htmlFor="csv-import-file">CSV file</Label>
                        <Input
                            ref={fileInputRef}
                            id="csv-import-file"
                            type="file"
                            accept=".csv,.txt"
                            onChange={(event) => {
                                const selected = event.target.files?.[0] ?? null;
                                setFile(selected);
                                setFileError(null);
                            }}
                        />
                        <InputError message={fileError ?? undefined} />
                    </div>

                    <div className="rounded-md border bg-muted/40 p-3">
                        <p className="mb-1.5 text-xs font-medium text-foreground">Expected format</p>
                        <pre className="overflow-x-auto font-mono text-xs text-muted-foreground">{sampleCsv}</pre>
                    </div>

                    {report && (
                        <div className="flex flex-col gap-3 rounded-md border bg-card p-3">
                            <div className="flex flex-wrap items-center gap-2">
                                <Badge variant="secondary">{report.imported_count} imported</Badge>
                                <Badge variant={report.failed_count > 0 ? 'destructive' : 'outline'}>
                                    {report.failed_count} failed
                                </Badge>
                                <span className="text-xs text-muted-foreground">of {report.total_rows} rows</span>
                            </div>

                            {report.errors.length > 0 && (
                                <div className="max-h-56 overflow-y-auto rounded-md border bg-background p-2">
                                    <ul className="flex flex-col gap-1.5 text-xs">
                                        {report.errors.map((err, index) => (
                                            <li key={`${err.row}-${index}`} className="text-destructive">
                                                <span className="font-mono font-medium">Row {err.row}:</span>{' '}
                                                {err.message}
                                            </li>
                                        ))}
                                    </ul>
                                </div>
                            )}
                        </div>
                    )}

                    <SheetFooter className="mt-auto border-t px-0 pt-4">
                        <Button type="submit" disabled={submitting}>
                            <Upload />
                            {submitting ? 'Importing...' : 'Import CSV'}
                        </Button>
                    </SheetFooter>
                </form>
            </SheetContent>
        </Sheet>
    );
}
