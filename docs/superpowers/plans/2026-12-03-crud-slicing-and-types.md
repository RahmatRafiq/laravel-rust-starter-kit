# CRUD Page Slicing & Shared Types Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Split `posts` and `roles` list/form views into `Index.tsx` + `Form.tsx` with server-side `create`/`edit` routes and centralize shared TypeScript types under `resources/js/types/`.

**Tech Stack:** Rust (`laravel-rust 0.1.4`), Inertia v3, React 19, TypeScript, Tailwind CSS v4.

---

### Task 1: Commit spec and plan docs

- [ ] Commit `docs/superpowers/specs/2026-12-03-crud-slicing-and-types-design.md` and `docs/superpowers/plans/2026-12-03-crud-slicing-and-types.md`.

### Task 2: Extract shared TypeScript types

- [ ] Create `resources/js/types/posts.ts` and `resources/js/types/roles.ts`; re-export from `resources/js/types/index.ts`.
- [ ] Update `resources/js/pages/users/Roles.tsx` to import shared `RoleOption` and `UserWithRoles` from `@/types`.
- [ ] Verify with `npm run types:check && npm run check:fix` and commit (`refactor(types): extract shared post and role typescript types`).

### Task 3: Slice `posts` resource (`index`, `create`, `edit` + `posts/Form.tsx`)

- [ ] Update `src/http/handlers/posts.rs` (`create`, `edit`, `redirect!(index)` on `store`/`update`, remove unneeded `categories` from `index`).
- [ ] Register `/posts/create` and `/posts/{post}/edit` in `src/routes/web.rs`.
- [ ] Create `resources/js/pages/posts/Form.tsx` and simplify `resources/js/pages/posts/Index.tsx` to table + links.
- [ ] Verify Rust & frontend checks, commit (`feat(posts): split posts index and create/edit form pages`).

### Task 4: Slice `roles` resource (`index`, `create`, `edit` + `roles/Form.tsx`)

- [ ] Update `src/http/handlers/roles.rs` (`create`, `edit`, `redirect!(index)` on `store`/`update`, remove unneeded `permissions` from `index`).
- [ ] Register `/roles/create` and `/roles/{role}/edit` in `src/routes/web.rs`.
- [ ] Create `resources/js/pages/roles/Form.tsx` and simplify `resources/js/pages/roles/Index.tsx` to table + links.
- [ ] Verify Rust & frontend checks, commit (`feat(roles): split roles index and create/edit form pages`).

### Task 5: Update and expand tests (`tests/posts.rs`, `tests/rbac.rs`)

- [ ] Add feature tests covering `/posts/create`, `/posts/{post}/edit` (valid, forbidden, trashed, 404) and `/roles/create`, `/roles/{role}/edit` (valid, forbidden, 404), plus redirect targets to `/posts` and `/roles`.
- [ ] Run full verification (`cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `npm run types:check`, `npm run check`, `npm run build`) and commit (`test(crud): test posts and roles create and edit pages`).
