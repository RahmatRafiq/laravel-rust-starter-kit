# Toast Notifications Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Migrate all application status feedback to a global dark-mode-aware Sonner toast system backed by `inertia::flash`.

**Architecture:** Install `sonner`, add shadcn/ui `Toaster` (`ui/sonner.tsx`) synced with `useAppearance()`, mount `<Toaster />` once at the Inertia app root (`app.tsx`) listening to `router.on('flash', ...)`, migrate backend `Redirect::with("status", ...)` handlers to `inertia::flash("toast", ...)`, and remove duplicate inline status `<Alert>` blocks across the 7 Inertia pages.

**Tech Stack:** `sonner`, `@inertiajs/react` (`v3.8`), React 19, Tailwind CSS v4, `lucide-react`, `laravel-rust 0.1.4` (`laravel::inertia::flash`).

---

### Task 1: Commit design & plan docs on `feat/toast`

**Files:**
- Create: `docs/superpowers/specs/2026-12-03-toast-notifications-design.md`
- Create: `docs/superpowers/plans/2026-12-03-toast-notifications.md`

- [ ] **Step 1:** Commit docs with `docs(toast): add toast notification design spec and plan`.

### Task 2: Add Sonner UI component and global root integration

**Files:**
- Modify: `package.json`, `package-lock.json`
- Create: `resources/js/components/ui/sonner.tsx`
- Create: `resources/js/lib/flash-toast.ts`
- Modify: `resources/js/app.tsx`

- [ ] **Step 1:** Install `sonner` via `npm install sonner`.
- [ ] **Step 2:** Create `resources/js/components/ui/sonner.tsx` wrapping `Toaster` from `sonner` with `useAppearance()` theme binding, semantic CSS tokens (`--popover`, `--popover-foreground`, `--border`), `lucide-react` icons, `position="bottom-right"`, `richColors`, and `closeButton`.
- [ ] **Step 3:** Create `resources/js/lib/flash-toast.ts` with `showFlashToast(flash)` supporting string (`toast.success`) and `{ type, message }` payloads.
- [ ] **Step 4:** Wire `<Toaster />` in `resources/js/app.tsx` using `createInertiaApp({ withApp })` and register `router.on('flash', ...)` plus `router.on('success', ...)` fallback for `props.status` (deduplicated).
- [ ] **Step 5:** Run `npm run types:check && npm run check:fix && npm run build`.
- [ ] **Step 6:** Commit with `feat(ui): add sonner toaster component and inertia flash listener`.

### Task 3: Migrate backend handlers from session `status` to `inertia::flash`

**Files:**
- Modify: `src/http/handlers/posts.rs`
- Modify: `src/http/handlers/restored_posts.rs`
- Modify: `src/http/handlers/purged_posts.rs`
- Modify: `src/http/handlers/categories.rs`
- Modify: `src/http/handlers/roles.rs`
- Modify: `src/http/handlers/permissions.rs`
- Modify: `src/http/handlers/user_roles.rs`
- Modify: `src/http/handlers/settings/profile.rs`
- Modify: `src/http/handlers/settings/password.rs`
- Modify: `src/http/handlers/auth/password_resets.rs`
- Modify: `src/http/handlers/auth/password_reset_links.rs`

- [ ] **Step 1:** Read the target lines of each handler and replace `Redirect::...().with("status", msg)` with `inertia::flash("toast", msg)?;` before returning the redirect.
- [ ] **Step 2:** Run `export PATH="$HOME/.cargo/bin:$PATH" && cargo fmt --check && cargo check --all-targets && cargo test`.
- [ ] **Step 3:** Commit with `refactor(inertia): migrate status redirects to inertia::flash toast`.

### Task 4: Remove inline status `<Alert>` banners from Inertia pages

**Files:**
- Modify: `resources/js/pages/auth/Login.tsx`
- Modify: `resources/js/pages/auth/ForgotPassword.tsx`
- Modify: `resources/js/pages/settings/Profile.tsx`
- Modify: `resources/js/pages/settings/Password.tsx`
- Modify: `resources/js/pages/posts/Index.tsx`
- Modify: `resources/js/pages/roles/Index.tsx`
- Modify: `resources/js/pages/users/Roles.tsx`

- [ ] **Step 1:** Remove unused `Alert`, `AlertDescription`, `status`, and `{status && <Alert>...}` blocks from each of the 7 pages (making sure inline category JSON create errors in `posts/Index.tsx` or unexpected errors also surface cleanly if appropriate).
- [ ] **Step 2:** Run `npm run types:check && npm run check:fix && npm run build`.
- [ ] **Step 3:** Commit with `refactor(ui): migrate pages from inline status alerts to global toast`.

### Task 5: Update and add feature tests for `inertia::flash`

**Files:**
- Modify: `tests/posts.rs`
- Modify: `tests/settings.rs`
- Modify: `tests/rbac.rs`
- Modify: `tests/auth.rs`

- [ ] **Step 1:** Add assertions using `assert_inertia().flash("toast", "...")` after follow-up `GET` with `.with_cookies_from(&redirect)` across posts, settings, rbac, and password reset flows.
- [ ] **Step 2:** Run full verification: `export PATH="$HOME/.cargo/bin:$PATH" && cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings && npm run types:check && npm run check && npm run build`.
- [ ] **Step 3:** Commit tests with `test(flash): assert inertia toast flash messages across feature suites`.
