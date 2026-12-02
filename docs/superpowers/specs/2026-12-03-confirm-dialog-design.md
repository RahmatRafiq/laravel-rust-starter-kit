# Confirm Dialog Design (`feat/confirm-dialog`)

**Base branch:** `feat/crud-slicing` (`d6a50c1`)
**Goal:** Prevent accidental irreversible actions by adding an accessible Radix `AlertDialog` UI primitive, a reusable `ConfirmDialog` wrapper, and modal confirmations across `posts`, `roles`, and `settings/Profile`.

## Architecture

1. **Accessible Primitive (`@radix-ui/react-alert-dialog` + `resources/js/components/ui/alert-dialog.tsx`)**
   - Install `@radix-ui/react-alert-dialog` and create shadcn/ui-aligned `AlertDialog*` primitives using `buttonVariants` (`outline`, `destructive`, `default`) and dark-mode-verified semantic tokens (`bg-background`, `text-foreground`, `border-border`, `bg-black/50 dark:bg-black/70`).

2. **Reusable Wrapper (`resources/js/components/ConfirmDialog.tsx`)**
   - DRY wrapper for standard state-driven destructive confirmations (`open`, `onOpenChange`, `title`, `description`, `confirmLabel`, `cancelLabel`, `variant`, `processing`, `onConfirm`).
   - Disables action buttons and prevents accidental double-submission while an Inertia request is `processing`.

3. **Destructive Action Integrations**
   - **`posts/Index.tsx`**: Require confirmation before permanent `Delete forever` (`DELETE /posts/{post}/force`). Reversible soft-delete (`Trash`) stays single-click since it can be undone via `Restore`.
   - **`roles/Index.tsx`**: Require confirmation before deleting a role (`DELETE /roles/{role}`).
   - **`settings/Profile.tsx`**: Upgrade the inline `Delete account` toggle into a modal `<AlertDialog>` containing the Inertia `<Form>` with `current_password` input and `resetOnError={['password']}` (matching Laravel starter conventions cleanly without form-vs-action conflicts).
