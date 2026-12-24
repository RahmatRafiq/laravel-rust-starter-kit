# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Attack detection, recorded as ten `attack.*` security events: path probes, 404 scans, SQL injection, XSS, path traversal, command and template injection, scanner user agents, credential stuffing, and malicious uploads (Windows or ELF executables, and files starting with `<?php`, `<?=`, `<%`, or `#!`). Stuffing and upload events alert on the first occurrence; probes, scans, and scanners do not alert. It inspects the path, query, `User-Agent`, and `Referer`, never request bodies, and blocks nothing but malicious uploads.
- CSV imports reject files that look like executables or server scripts.
- `SECURITY_SCAN_THRESHOLD`, `SECURITY_SCAN_WINDOW_MINUTES`, `SECURITY_STUFFING_THRESHOLD`, and `SECURITY_STUFFING_WINDOW_MINUTES` settings.
- "Attacks (24h)" card on `/security`, and a demo event per attack kind in the seeder.
- Typed security event catalog (`SecurityEventKind`); handlers emit domain events that one listener module records.
- New security events: `auth.registered`, `auth.password_changed`, `auth.password_reset_requested` (from the forgot-password form), `auth.password_reset`, `user.updated` (changed field names only), `user.email_changed`, `user.account_deleted`, `role.deleted`, `permission.created`, and `request.throttled` (`429` responses, also covered by spike alerts).
- Account notices emailed when the password is changed from Settings and, to the old address, when the email address changes.
- Index on `security_events.created_at` (run `migrate`).
- Event detail sheet on `/security` with a summary view and a raw JSON view with a copy button; the event name, in a pinned leftmost column, opens it.
- Request context on new security events in a `context` column (run `migrate`): `request_id`, method, route pattern, and impersonator. Events recorded before this, or outside a request, have none.
- Search security events by exact request ID.
- Demo security events from the seeder carry a request context, including an action taken during impersonation, so the detail sheet shows complete data.

### Changed
- `CsvImportDialog` renamed `CsvImportSheet` (it is a side sheet; `*Dialog` is reserved for centered modals).
- Upgraded `laravel-rust` from `0.4` to `0.5`.
- A locked-out login now shows a validation error on the email field instead of a `429` page; logins use the framework limiter (5 per minute per email and IPv4 address or IPv6 `/64` network).
- `auth.rate_limited`, `authz.denied`, and `request.throttled` are capped per client network (IPv4 address or IPv6 `/64`) and subject: a burst of `SECURITY_SPIKE_THRESHOLD`, then about that many per `SECURITY_SPIKE_WINDOW_MINUTES`.
- The `403` middleware is now `record_denied_requests` and also records `429` responses.
- Severity rules are cached, and retention pruning deletes in batches of 1,000.
- The event detail sheet replaces the expandable metadata rows on `/security`.

### Fixed
- An unauthorized export is recorded at most once (`authz.denied`) instead of also as `export.denied`.
- A failure while recording a security event no longer fails the request.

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
