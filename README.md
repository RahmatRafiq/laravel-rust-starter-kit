# Laravel for Rust Starter Kit

A community starter kit for [Laravel for Rust](https://laravel.com/rust) (`0.5`) with built-in security observability, dev-only user impersonation, and tracked DataTable CSV export/import — built on Rust + PostgreSQL with an Inertia v3 + React 19 + TypeScript + Tailwind v4 + shadcn/ui frontend. It is open source and not an official Laravel project.

**Website:** https://rahmatrafiq.github.io/laravel-rust-starter-kit/

![Welcome page](.github/screenshots/welcome.webp)

## Built-In Features

This starter kit builds on the official Laravel for Rust skeleton with a focus on **built-in security basics** (audit trail, safe dev impersonation, and tracked exports) while staying lean and easy to maintain:

- **Authentication & email verification** — registration, login (rate limited; a locked-out attempt shows an error on the email field), logout, password reset (rate limited), and email verification. Unverified users can still reach their settings to fix a mistyped address.
- **Settings** — profile, password, account deletion, and light/dark/system appearance.
- **Roles & permissions** — policy-based RBAC with permissions loaded once per request. Non-admins can only grant permissions they already hold, and the last administrator can never be removed.
- **Users & dev-only impersonation** — create, edit, and delete accounts (new users receive a password setup link). In `APP_ENV=local` (and `testing`), administrators can impersonate non-admin accounts with a visible banner and stop button; impersonation is automatically disabled in `staging` and `production`.
- **Security Events** — application-layer audit log at `/security` with a typed event catalog, async queue recording (`RecordSecurityEvent`), authentication, account, role, permission, impersonation, and export/import events, and a single middleware hook for `403` denials (`authz.denied`, excluding CSRF mismatches) and `429` responses (`request.throttled`). Noisy events are capped per client network (IPv4 address or IPv6 `/64`) and subject, metadata is sanitized (never stores passwords, tokens, secrets, or request bodies), events recorded during a request also carry its context (request ID, method, route pattern, and any impersonator; the request ID is a correlation aid, not proof of origin, see [`SECURITY.md`](SECURITY.md)), a detail sheet shows each event as a summary or raw JSON, and the log comes with DataTable filters (event, user, date range), search (including by exact request ID), scheduled spike alerts emailed to admins, and daily retention pruning (default: 90 days).
- **Attack detection** — probes, 404 scans, SQL injection, XSS, path traversal, command and template injection, scanner tools, credential stuffing, and malicious CSV uploads are recorded as `attack.*` security events with an "Attacks (24h)" card and spike alerts (not for probes, scans, or scanner tools). It detects and records, and blocks only malicious uploads; use a WAF or `fail2ban` to block. See [`SECURITY.md`](SECURITY.md#attack-detection).
- **Tracked CSV export/import** — server-filtered CSV exports for `users` and `posts` gated by per-table permissions, capped by configurable row limits, protected against CSV formula injection, with sensitive user fields excluded and emails masked by default. Every export records `export.requested` before generating the file; completed and row-limit-denied exports then record `export.completed` or `export.denied` (metadata only, never row contents). A missing permission is recorded as `authz.denied`, which is capped per client network (IPv4 address or IPv6 `/64`) and route, so beyond the cap a denied export may leave only `export.requested`. CSV imports validate per row, report line-level errors, and record `import.completed`.
- **Posts demo & UI primitives** — posts with drafts, preview sheet, soft delete, restore, and scheduled permanent deletion (30 days), inline category creation, plus reusable shadcn/ui components (`DataTable`, `Combobox`, `DatePicker` with month/year views, `CsvImportSheet`, `ConfirmDialog`, toasts).

![Users table with inline role assignment](.github/screenshots/users.webp)

> **Scope note:** This kit intentionally focuses on application-layer security auditing and baseline safeguards. It does **not** include billing, multi-tenancy, 2FA, or MCP. See [`SECURITY.md`](SECURITY.md) for an honest overview of what is and is not covered.

### Requirements

- Rust 1.99 or newer
- Node.js 22.18+ or 24.11+
- PostgreSQL

### Getting Started (Verified from Fresh Clone)

```bash
cp .env.example .env            # point DATABASE_URL at your PostgreSQL database
npm install
cargo run -- key:generate
cargo run -- migrate            # offers to create the database if it doesn't exist
cargo run -- db:seed
npm run dev                     # server, queue worker, and Vite together
```

Then open `http://localhost:8000`. If you have the `laravel` CLI installed, `laravel <command>` is equivalent to `cargo run -- <command>`.

### Security Environment Variables

| Variable | Default | Purpose |
| --- | --- | --- |
| `SECURITY_SPIKE_THRESHOLD` | `20` | Minimum events within the window to trigger an admin alert email (`attack.credential_stuffing` and `attack.malicious_upload` alert on the first; `attack.probe`, `attack.scan`, and `attack.scanner` never alert). Also the cap (a burst of this many, then about this many per window) for `auth.rate_limited`, `authz.denied`, and `request.throttled` per client network (IPv4 address or IPv6 `/64`) and subject, and for each `attack.*` kind per client network, ignoring the subject. `0` disables spike alerts, but capped events still keep at most 1 per window |
| `SECURITY_SPIKE_WINDOW_MINUTES` | `15` | Rolling window (and cooldown) for spike detection and the event cap |
| `SECURITY_SCAN_THRESHOLD` | `20` | `404`s from one client network within the window before `attack.scan` is recorded; `0` disables it |
| `SECURITY_SCAN_WINDOW_MINUTES` | `5` | Fixed window for scan detection |
| `SECURITY_STUFFING_THRESHOLD` | `10` | Distinct emails failing login from one client network before `attack.credential_stuffing` is recorded; `0` disables it |
| `SECURITY_STUFFING_WINDOW_MINUTES` | `10` | Fixed window for credential stuffing detection |
| `SECURITY_RETENTION_DAYS` | `90` | Days before old `security_events` rows are pruned |
| `SECURITY_EXPORT_MAX_ROWS` | `1000` | Maximum matched rows allowed per CSV export |
| `SECURITY_IMPORT_MAX_ROWS` | `500` | Maximum data rows allowed per CSV import |

### Seeded Accounts

`db:seed` creates these accounts, both with the password `password`:

| Email | Role |
| --- | --- |
| `admin@example.com` | `admin` — every permission |
| `test@example.com` | `member` — no extra permissions |

It also creates an `editor` role with `roles.view` and `posts.manage`, which no seeded account holds.

> **WARNING:** Seeded accounts (`admin@example.com` / `test@example.com`, password `password`) are **strictly for local development**. Never run the seeder or keep these credentials in a production database.

### Email

Verification, password reset, password setup, account notice, and security spike alert emails use `MAIL_MAILER=log` locally so links and alerts are printed straight to your `npm run dev` log without needing a mail server. In production, the shortest path to real email is [Resend](https://resend.com): set `MAIL_MAILER=resend` and `RESEND_API_KEY`.

Two account notices are queued to protect the account owner: one when the password is changed from Settings, and one, sent to the **old** address, when the email address is changed (from Settings or by a user manager).

### Permissions

The seeder defines the following permissions. Users with the `admin` role pass every check.

| Permission | Allows |
| --- | --- |
| `roles.view` | Viewing roles and permissions |
| `roles.manage` | Creating, updating, and deleting roles |
| `users.manage` | Creating, updating, and deleting users (admins may modify other admins, never themselves) |
| `users.manage_roles` | Assigning roles to users |
| `users.export` | Exporting filtered users to CSV (emails masked, secrets excluded) |
| `posts.manage` | Seeing other users' drafts and trashed posts, and editing, trashing, and restoring any post |
| `posts.force_delete` | Permanently deleting trashed posts |
| `posts.export` | Exporting filtered posts to CSV |
| `security.view` | Viewing and filtering the Security Events audit log at `/security` |

### Development

| Task | Command |
| --- | --- |
| Run tests | `cargo test` |
| Lint / format Rust | `cargo clippy --all-targets -- -D warnings` / `cargo fmt --check` |
| Typecheck frontend | `npm run types:check` |
| Lint / format frontend | `npm run check` / `npm run check:fix` |
| Build assets | `npm run build` / `npm run build:ssr` |
| Run the scheduler locally | `cargo run -- schedule:work` |
| Build the static landing page | `npm run build:pages` (deployed to GitHub Pages on push to `0.x`) |

`npm run dev` doesn't run the scheduler. In production, add a cron entry that runs `schedule:run` every minute, as the [scheduling docs](https://laravel.com/rust/docs/scheduling) describe.

### Documentation

- [`ARCHITECTURE.md`](ARCHITECTURE.md) — directory layout, audit flow, impersonation, and export/import design
- [`SECURITY.md`](SECURITY.md) — honest security scope, limitations, and vulnerability reporting
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — contributor workflow, commit conventions, and verification checklist
- [`CHANGELOG.md`](CHANGELOG.md) — release history and planned `v0.2` items
- [`AGENTS.md`](AGENTS.md) — coding conventions and agent skill guide

## License

This starter kit, like Laravel for Rust, is open-sourced software licensed under the [MIT license](LICENSE.md).
