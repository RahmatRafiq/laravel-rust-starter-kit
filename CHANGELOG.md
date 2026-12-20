# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Planned for v0.2
- CLI CRUD generator once the core starter kit patterns stabilize.

## [0.1.0] - 2026-12-21

Initial open-source release of the Laravel for Rust Starter Kit with built-in application-layer security auditing, dev-only impersonation, and tracked DataTable CSV exports/imports.

### Added
- **Security Events (`/security`):**
  - `security_events` table with `(event, created_at)` and `(user_id, created_at)` indexes.
  - `SecurityEvent::record(...)` helper backed by the queued `RecordSecurityEvent` job with recursive sensitive-key sanitization (never stores passwords, tokens, secrets, or request bodies).
  - Single-point `403` middleware hook (`record_authorization_denials`) capturing `authz.denied` while excluding CSRF `TokenMismatch`.
  - Event tracking across authentication (`auth.login_success`, `auth.login_failed`, `auth.rate_limited`), role assignments (`role.assigned`), role permission updates (`role.permissions_changed`), user lifecycle (`user.created`, `user.deleted`), impersonation (`impersonation.started`, `impersonation.stopped`), and CSV export/import (`export.requested`, `export.completed`, `export.denied`, `import.completed`).
  - Admin Security DataTable gated by `security.view`, with `Combobox` event/user filters, `DatePicker` date-range picker (day/month/year views), search, and expandable metadata rows.
  - Scheduled spike detection (`detect_security_spikes`, emailing admins once per rolling window) and daily retention pruning (`prune_security_events`, default 90 days), configurable via `SECURITY_*` environment variables.
- **Dev-Only User Impersonation:**
  - Enabled exclusively in `APP_ENV=local` and `APP_ENV=testing` (`UserPolicy::impersonation_enabled()`).
  - Restricted to administrators; prevents impersonating yourself, other administrators, or nesting impersonation sessions.
  - `DELETE /impersonation` remains reachable for unverified impersonated users; re-verifies the original admin account on exit; logs `impersonation.stopped` on stop or logout.
  - Persistent `ImpersonationBanner` mounted in both `AppLayout` and `AuthLayout`.
- **Tracked CSV Export & Import:**
  - Zero-dependency RFC 4180 CSV parser, spreadsheet formula-injection protection, and email masking (`src/support/csv.rs`).
  - Permission-gated exports (`users.export`, `posts.export`) enforcing `SECURITY_EXPORT_MAX_ROWS`, masking user emails, excluding `password`/`remember_token`, attaching `X-Export-Id`, and recording `export.requested` → `export.completed` / `export.denied` without row contents.
  - Per-row validated CSV imports (`POST /users/import`, `POST /posts/import`) enforcing `SECURITY_IMPORT_MAX_ROWS`, flashing detailed line-level error reports, and recording `import.completed`.
  - Reusable `CsvImportDialog` and DataTable toolbar buttons on Users and Posts pages.
- **Foundation & UI:**
  - Authentication, rate-limited login & password resets, email verification, profile/password/appearance settings, policy-based RBAC, Users CRUD, Posts & Categories CRUD demo, and server-side DataTable.
  - Reusable `Combobox` and `DatePicker` (with month/year/decade views) shadcn/ui components.
- **Open-Source Documentation & CI:**
  - Updated `README.md`, `ARCHITECTURE.md`, honest `SECURITY.md`, `CONTRIBUTING.md`, GitHub issue/PR templates, and `CHANGELOG.md`.
  - CI runs `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (PostgreSQL), `npm run types:check`, `npm run check`, `npm run build`, `npm run build:ssr`, and `npm run build:pages`.

### Changed
- Upgraded `laravel-rust` from `0.1.4` to `0.4.0` (module-level `migrations!`, unified `laravel::db::Transaction`, built-in `/api/{fallback}`, removed obsolete CSRF fallback workaround).
- Synced `.agents/skills/` and `AGENTS.md` with upstream `laravel/rust` `0.x` (including `docs-path.mjs`, `ai-sdk`, and `upgrading-laravel-rust`).
- Updated frontend dependencies (`@inertiajs/react` & `@inertiajs/vite` `3.12`, `nodemon` `3.1.14`, minor/patch updates) and dev watcher scripts for migrations/schema.
