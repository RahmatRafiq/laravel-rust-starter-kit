# Architecture

This document gives contributors a quick map of how the Laravel for Rust Starter Kit is structured and how its security-focused features fit together.

## Stack

- **Backend:** Rust (edition 2024), `laravel-rust` `0.5`, PostgreSQL
- **Frontend:** Inertia v3, React 19, TypeScript, Tailwind CSS v4, shadcn/ui, Vite Plus
- **Queue / Cache / Mail:** Laravel's built-in queue (`database` locally, `sync` in tests), cache, mail (`log` locally), and scheduler

## Directory Layout

| Path | Responsibility |
| --- | --- |
| `src/app.rs` | Application wiring: module-level `migrations!`, auth session guard, routing, and web middleware |
| `src/routes/` | `web.rs`, `api.rs`, `channels.rs` route definitions |
| `src/http/handlers/` | Lean CRUD handlers and focused sub-resource modules (`impersonations.rs`, `user_exports.rs`, `user_imports.rs`, `post_exports.rs`, `post_imports.rs`, `restored_posts.rs`, `purged_posts.rs`, `user_roles.rs`) |
| `src/http/middleware/` | `HandleInertiaRequests` (shared props, error page), `detect_attacks`, `capture_security_context`, and `record_denied_requests` (`security_audit.rs`) |
| `src/models/` | Colocated model + `#[policy]` + `#[factory]` per file (`user.rs`, `role.rs`, `permission.rs`, `post.rs`, `category.rs`, `security_event.rs`) |
| `src/events/` | Domain events, grouped by area (`auth.rs`, `accounts.rs`, `access.rs`, `data_transfer.rs`) |
| `src/listeners/` | `security.rs` (records audit events) and `account_notifications.rs` (password and email change notices) |
| `src/jobs/` | Queued jobs (`RecordSecurityEvent`) — must be declared in `src/lib.rs` so `#[job]` is discovered |
| `src/mail/` | Mailables (`SecuritySpikeAlert`, `PasswordChangedNotice`, `EmailChangedNotice`) paired with templates in `resources/views/mail/` |
| `src/console/` | Console commands and `#[schedule::tasks]` definitions (`detect_security_spikes`, `prune_security_events`, `prune_trashed_posts`) |
| `src/config/` | Typed config sections (`database.rs`, `cors.rs`, `security.rs`, `services.rs`) |
| `src/support/` | Shared utilities (`csv.rs`: RFC 4180 parser, formula-safe writer, email masking, import report types, and the malicious upload check, which records an event; `attack_signatures.rs`: the signature engine, built on `regex` and `percent-encoding`; `window_counter.rs`) |
| `database/migrations/` | Forward-only Rust migrations using `laravel::db::Transaction` |
| `database/seeders/` | Idempotent seeders for permissions, roles, demo users, and sample posts |
| `resources/js/` | Inertia pages, layouts (`AppLayout`, `AuthLayout`), reusable UI (`DataTable`, `Combobox`, `DatePicker`, `CsvImportSheet`, `ImpersonationBanner`), and shared TS types |
| `tests/` | Integration/feature tests using `#[laravel::test]` with automatic DB transaction rollback |

## Key Flows

### 1. Security Events (Audit Trail)

```text
HTTP Request
  -> detect_attacks (global, before the session: signature match -> attack.*;
                     too many 404s from one network -> attack.scan)
  -> capture_security_context (IP, user agent, request ID, method, route pattern,
                               and impersonator ID into hidden request context)
  -> record_denied_requests (403 -> authz.denied, except CSRF TokenMismatch;
                             429 -> request.throttled)
  -> Handler
       -> domain event (kit events in src/events/, or the framework's
          LoginFailed, LoginThrottled, PasswordReset, Registered)
       -> listener in src/listeners/security.rs
  -> SecurityEvent::record(SecurityEventKind::...).dispatch()
       (caps noisy kinds, then sanitizes metadata recursively: strips password,
        token, secret, cookie, authorization, credential, api_key, csrf, session,
        raw_body, body)
  -> RecordSecurityEvent queued job (async insert into security_events)
  -> /security admin DataTable (gated by security.view)
```

- The nullable `context` column holds `{request_id, method, route?, impersonator?: {id, email}}`, and is `null` outside a request (console, scheduler); a job dispatched from a request inherits that request's context. `route` is the matched route pattern (such as `/users/{user}`), never the raw path. The impersonator's email is a snapshot taken when the queued job writes the event (`null` if the account no longer exists by then). `impersonation.started` has no impersonator, since the admin is already the actor.
- `request_id` keeps a client-supplied `X-Request-Id` header, so treat it as a correlation aid rather than proof of origin. It is reliable only when a trusted proxy overwrites the header.
- Request payloads and bodies are deliberately never stored, in line with OWASP's advice to keep sensitive data out of logs.
- On `/security`, the pinned event name opens `SecurityEventSheet` (summary and raw JSON tabs). The search box also matches an exact request ID.
- `SecurityEventKind` (`src/models/security_event.rs`) is the catalog: it defines each event name, its default severity, and whether it is spike monitored or capped. Severity overrides are cached and invalidated when changed.
- Recording never fails the request; errors are reported.
- `auth.rate_limited`, `authz.denied`, and `request.throttled` are capped per client network (IPv4 address or IPv6 `/64`) and subject: a burst of `SECURITY_SPIKE_THRESHOLD`, then about that many per `SECURITY_SPIKE_WINDOW_MINUTES`. This limits repeats from one client network and subject (not a global limit; `auth.login_failed` is not capped) while still letting the spike alert trip.
- Attack detection: `detect_attacks` matches `support/attack_signatures.rs` against the path, query, `User-Agent`, and `Referer` (never bodies). Signature events have no user, route pattern, or impersonator. `attack.scan` has no user; its route is the route that served the `404` which crossed the threshold, usually `/{fallback}`. Credential stuffing is counted in the failed-login listener, and both CSV importers check file bytes before parsing and reject a match. Attack kinds are capped per kind and client network, ignoring the subject. Nothing else is blocked; see [`SECURITY.md`](SECURITY.md#attack-detection) for the kinds and thresholds.
- Logins are limited to 5 per minute per email and client network (IPv4 address or IPv6 `/64`); a locked-out attempt returns a validation error on the email field.
- `PasswordChanged` and `EmailChanged` are also heard by `account_notifications.rs`, which queues a notice to the owner (to the old address for an email change).

Scheduled tasks in `src/console/mod.rs`:
- `detect_security_spikes` (every 5 minutes): counts each spike-monitored kind (`auth.login_failed`, `auth.rate_limited`, `authz.denied`, `request.throttled`, and every `attack.*` kind except `attack.probe`, `attack.scan`, and `attack.scanner`) over `SECURITY_SPIKE_WINDOW_MINUTES`. When a count reaches `SECURITY_SPIKE_THRESHOLD` (1 for `attack.credential_stuffing` and `attack.malicious_upload`), it deduplicates with `cache::add` per window and queues `SecuritySpikeAlert` to all admins.
- `prune_security_events` (daily): deletes rows older than `SECURITY_RETENTION_DAYS` (default `90`) in batches of 1,000.

### 2. Dev-Only Impersonation

- Enabled **only** when `APP_ENV` is `local` or `testing` (`UserPolicy::impersonation_enabled()`).
- `UserPolicy::impersonate` requires the `admin` role and forbids targeting yourself or another administrator.
- `POST /users/{user}/impersonate` stores `impersonator_id` in the session after `auth.login(&target)`, clears Inertia history, and records `impersonation.started`.
- `DELETE /impersonation` lives in the `Authenticate` group **without** `RequireVerifiedEmail` so an admin impersonating an unverified user can always return. It re-verifies that the original user still exists and still holds `admin`, restores the session (or logs out cleanly if invalid), and records `impersonation.stopped`.
- `POST /logout` while impersonating also records `impersonation.stopped` (`reason: "logout"`).
- `ImpersonationBanner` renders in both `AppLayout` and `AuthLayout`.

### 3. Tracked CSV Export & Import

- **Export** (`GET /users/export`, `GET /posts/export`):
  1. Generate a `uuid7` `export_id` and record `export.requested` **before** checking/building the file.
  2. Check `users.export` / `posts.export` permission; on failure, return `403`, which is recorded at most once as `authz.denied` (subject to the per client network and subject cap).
  3. Apply the same search/filter/sort (and post visibility) rules as the DataTable and count rows against `SECURITY_EXPORT_MAX_ROWS`; if exceeded, record `export.denied` (`reason: "row_limit_exceeded"`) and return `422`.
  4. Never export `password` or `remember_token`; mask user emails by default (`a***@example.com`); prefix spreadsheet formula triggers (`=`, `+`, `-`, `@`, `\t`, `\r`) with `'`.
  5. Record `export.completed` (metadata only: `export_id`, `table`, `row_count`, `columns`, `filters` — never row data) and stream `Download` with header `X-Export-Id`.
- **Import** (`POST /users/import`, `POST /posts/import`):
  - Gated by `UserPolicy::create` / `PostPolicy::create`.
  - Validates `.csv`/`.txt` extension, max 2 MB, required headers, and `SECURITY_IMPORT_MAX_ROWS`.
  - Validates each row independently, persists valid rows, flashes an `import_report` with per-row errors, and records `import.completed` (counts only, never row data).

## Deliberate Non-Goals (v0.1)

To stay focused and maintainable as an open-source starter kit, v0.1 intentionally omits:
- Billing, multi-tenancy, 2FA, and MCP servers
- Mandatory export reason fields, daily export quotas, watermarks, and dual approval

A CLI CRUD generator is deferred to `v0.2` once these core patterns stabilize.
