# CRUD Page Slicing & Shared TypeScript Types Design (`feat/crud-slicing`)

**Base branch:** `feat/toast` (`9ac8c60`)
**Goal:** Slice bloated `posts/Index.tsx` (472 lines) and `roles/Index.tsx` (371 lines) into dedicated `Index.tsx` and `Form.tsx` Inertia pages backed by standard Laravel `create` / `edit` routes, and extract shared TypeScript interfaces into `resources/js/types/`.

## Architecture

1. **Shared TypeScript Types (`resources/js/types/`)**
   - Extract domain types shared across multiple pages out of page files:
     - `resources/js/types/posts.ts`: `PostView`, `CategoryItem`, `PostAuthor`, `PostCategory`, `PostAbilities`, `PostRow`, `PostCounts`, `PostFormData`.
     - `resources/js/types/roles.ts`: `PermissionItem`, `RoleOption`, `RoleItem`, `RoleFormData`, `UserWithRoles`.
     - Re-export via `resources/js/types/index.ts`.
   - Keep single-page `Props` interfaces inside each page file per `.agents/skills/inertia-frontend/SKILL.md`.

2. **Standard Resource Routes & Server-Validated `edit` (`src/routes/web.rs`)**
   - Posts: `GET /posts/create` (`posts::create`), `GET /posts/{post}/edit` (`posts::edit`).
   - Roles: `GET /roles/create` (`roles::create`), `GET /roles/{role}/edit` (`roles::edit`).
   - Route model binding validates IDs on the server (`404` for unknown IDs) and handler policy checks enforce permissions (`403` for unauthorized/trashed resources) before rendering `Form.tsx`.
   - `store` and `update` redirect to `index` (`redirect!(index)`) instead of `Redirect::back()` so saving on `/create` or `/{id}/edit` returns users to the list with the flash toast.
   - `index` handlers drop unused form options (`categories` / `permissions`) since the list pages no longer embed forms.

3. **Shared `Form.tsx` Pages (`resources/js/pages/posts/Form.tsx`, `resources/js/pages/roles/Form.tsx`)**
   - Single `Form.tsx` page per resource receives nullable `post` / `role` (`null` -> Create via `POST`, present -> Edit via `PATCH`) — DRY, no duplicated `Create.tsx` + `Edit.tsx` wrappers.
   - Keep inline Combobox creation (`POST /categories`, `POST /permissions`), which uses `Redirect::back()` to reload options in place on the form page.
   - `Index.tsx` pages become lean table + row action views linking to `/create` and `/{id}/edit` via `<Link>`.
