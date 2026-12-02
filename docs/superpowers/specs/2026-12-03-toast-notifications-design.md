# Toast Notifications Design (`feat/toast`)

**Base branch:** `feat/dark-mode` (`5172410`)
**Goal:** Replace inline per-page `status` alert banners with a single global, dark-mode-aware Toast UI (`sonner`) backed by Inertia v3 native flash data (`inertia::flash`).

## Architecture & Decisions

1. **Toast UI Component (`sonner` + `resources/js/components/ui/sonner.tsx`)**
   - Install `sonner` (shadcn/ui v4's standard toast library, replacing deprecated `@radix-ui/react-toast`).
   - Create `resources/js/components/ui/sonner.tsx` exposing `<Toaster />` wrapped in shadcn/ui's Tailwind v4 styling:
     - Position: `bottom-right` (stable, does not overlap top-right `AppearanceToggle` / user controls or sidebar header).
     - Theme: bound dynamically to `useAppearance()` (`light` / `dark` / `system`) with CSS custom properties (`--normal-bg: var(--popover)`, `--normal-text: var(--popover-foreground)`, `--normal-border: var(--border)`) plus `richColors` and `closeButton` for clarity and accessible dismissal.
     - Icons: `lucide-react` (`CircleCheckIcon`, `InfoIcon`, `TriangleAlertIcon`, `OctagonXIcon`, `Loader2Icon`).

2. **Global Flash Bridge (`resources/js/lib/flash-toast.ts` + `resources/js/app.tsx`)**
   - Support two payload shapes on `page.flash.toast`:
     - Plain string (matches `laravel-rust` `docs/inertia.md#flash-data`): renders `toast.success(message)`.
     - Typed object `{ type?: 'success' | 'error' | 'info' | 'warning'; message: string }`: dispatches `toast[type](message)`.
   - Bridge fallback `props.status` (e.g., pre-middleware session status from `HandleInertiaRequests::share`) cleanly without duplicating toasts for identical initial/navigation payloads.
   - Register `router.on('flash', (event) => showFlashToast(event.detail.flash))` once on the client (handling initial SSR/CSR microtask flash, redirect flash after mutations, partial reloads, and `router.flash(...)`) and mount `<Toaster />` once via `createInertiaApp({ withApp })` in `resources/js/app.tsx`.
   - Zero per-page or per-layout `<Toaster />` duplication (DRY).

3. **Backend Migration (`inertia::flash`)**
   - Update handlers returning `Redirect::...().with("status", ...)` (15 call sites across `auth/*`, `settings/*`, `posts`, `restored_posts`, `purged_posts`, `categories`, `roles`, `permissions`, `user_roles`) to call `inertia::flash("toast", ...)?;` before returning the redirect.
   - Using `inertia::flash` delivers notices via `page.flash` rather than cached `page.props`, preventing old notices from reappearing on browser Back navigation.
   - Keep `status` in `HandleInertiaRequests::share` as a minimal fallback for pre-middleware session redirects.

4. **Frontend Full Migration**
   - Remove duplicate `{status && <Alert variant="success">...</Alert>}` blocks and unused `Alert`/`status` imports/reads across all 7 pages (`auth/Login`, `auth/ForgotPassword`, `settings/Profile`, `settings/Password`, `posts/Index`, `roles/Index`, `users/Roles`).
   - Add client-side error toast feedback only where a non-form inline fetch could fail silently (e.g. `createCategoryInline` JSON call if needed — otherwise existing Inertia `<Form>` / `useForm` validation errors stay inline via `<InputError />` as intended).

5. **Verification**
   - Backend Rust tests verifying `assert_inertia().flash("toast", ...)` after redirect mutations (`tests/posts.rs`, `tests/settings.rs`, `tests/rbac.rs`, `tests/auth.rs`).
   - `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `npm run types:check`, `npm run check`, and `npm run build`.
