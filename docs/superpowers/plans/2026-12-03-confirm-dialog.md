# Confirm Dialog Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add `AlertDialog` UI primitive + `ConfirmDialog` wrapper and wire modal confirmations on irreversible actions in `posts`, `roles`, and `settings/Profile`.

**Tech Stack:** `@radix-ui/react-alert-dialog`, React 19, Tailwind CSS v4, Inertia v3.

---

### Task 1: Commit design spec and plan

- [ ] Commit `docs/superpowers/specs/2026-12-03-confirm-dialog-design.md` and `docs/superpowers/plans/2026-12-03-confirm-dialog.md`.

### Task 2: Add `AlertDialog` UI primitive and `ConfirmDialog` wrapper

- [ ] Install `@radix-ui/react-alert-dialog`.
- [ ] Create `resources/js/components/ui/alert-dialog.tsx` and `resources/js/components/ConfirmDialog.tsx`.
- [ ] Run `npm run types:check && npm run check:fix` and commit (`feat(ui): add AlertDialog primitive and ConfirmDialog component`).

### Task 3: Integrate confirmation dialogs into `posts`, `roles`, and `settings/Profile`

- [ ] Add `ConfirmDialog` for permanent post deletion (`Delete forever`) in `resources/js/pages/posts/Index.tsx`.
- [ ] Add `ConfirmDialog` for role deletion (`Delete`) in `resources/js/pages/roles/Index.tsx`.
- [ ] Replace inline `confirmingDelete` card in `resources/js/pages/settings/Profile.tsx` with `<AlertDialog>` modal wrapping `<Form action="/settings/profile" method="delete">`.
- [ ] Run full verification (`cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `npm run types:check`, `npm run check`, `npm run build`) and commit (`feat(ui): confirm irreversible deletes with dialogs`).
