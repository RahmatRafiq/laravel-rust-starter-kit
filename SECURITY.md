# Security Policy

## Scope of Built-In Safeguards

This starter kit provides **application-layer audit trails and baseline preventive safeguards**. Specifically, it covers:

- **Application audit trail (`security_events`):** Records login success/failure/rate limits, registrations, password changes, reset requests, and resets, `403` authorization denials (excluding CSRF `TokenMismatch`), `429` throttled requests, role assignments, role permission changes and role deletion, permission creation, user creation/update/deletion from user management (admin create/update/delete), email changes, account self-deletion, severity rule changes, dev-only impersonation start/stop, CSV export requests/completions/denials, and CSV import completions. Users imported from CSV are recorded as one `import.completed`, and a self-service name change in Settings is not recorded. Rate-limit, authorization-denial, and throttling events are capped per client network (IPv4 address or IPv6 `/64`) and subject: a burst of `SECURITY_SPIKE_THRESHOLD`, then about that many per `SECURITY_SPIKE_WINDOW_MINUTES`, are kept and the rest dropped. A threshold of `0` disables spike alerts, but capped events still keep at most 1 per client network and subject per window.
- **Metadata sanitization:** `SecurityEvent::record(...)` and the `RecordSecurityEvent` job recursively strip sensitive keys (`password`, `token`, `secret`, `cookie`, `authorization`, `credential`, `api_key`, `csrf`, `session`, `raw_body`, `body`) and never store raw request bodies or exported/imported row contents.
- **Request context:** Events recorded during a request store the request ID, method, matched route pattern (not the raw path), and, during impersonation, the impersonator's ID and email. Request payloads and bodies are deliberately not stored, in line with OWASP's advice to keep sensitive data out of logs. The request ID honours a client-supplied `X-Request-Id`, so it is a correlation aid, not proof of origin; it is reliable only when a trusted proxy overwrites the header.
- **Centralized `403` and `429` capture:** A single `web` middleware (`record_denied_requests`) logs authorization denials from both handler `authorize(...)` calls and `#[validate(authorize(...))]` form hooks, plus throttled requests.
- **Alerting & retention:** Scheduled tasks detect spikes in failed logins, rate limits, authorization denials, throttled requests, and attack kinds other than probes, scans, and scanner user agents (emailing administrators with per-window deduplication) and prune events older than `SECURITY_RETENTION_DAYS` (default `90`).
- **Account notices:** The owner is emailed when their password is changed from Settings, and at their old address when their email changes.
- **Dev-only impersonation:** Restricted to `APP_ENV=local` and `APP_ENV=testing`, limited to administrators, forbids targeting yourself or other administrators, and always logs start/stop events.
- **Tracked CSV exports:** Requires per-table permissions (`users.export`, `posts.export`), enforces `SECURITY_EXPORT_MAX_ROWS`, excludes `password` and `remember_token`, masks user email addresses by default, and prefixes spreadsheet formula triggers (`=`, `+`, `-`, `@`, `\t`, `\r`) to mitigate CSV injection.
- **Framework defaults:** Bcrypt password hashing, session CSRF protection, rate-limited login and password reset endpoints, and policy-based RBAC with privilege-escalation guards.

## Attack Detection

**This is detection, not protection.** Attacks are recorded as security events; nothing is blocked except a CSV upload with malicious content. Put a WAF or `fail2ban` in front of the application if you need to block.

| Event | Default severity | Recorded when |
| --- | --- | --- |
| `attack.probe` | high | The path targets a known sensitive or foreign file, such as `/.env`, `/wp-admin`, or `*.php`, or has a `.env` or `.git` segment at any depth |
| `attack.scan` | warning | One client network gets more than `SECURITY_SCAN_THRESHOLD` `404`s within `SECURITY_SCAN_WINDOW_MINUTES` |
| `attack.sqli` | high | A SQL injection signature in the path or query |
| `attack.xss` | warning | A cross-site scripting signature in the path or query |
| `attack.path_traversal` | high | A path traversal signature in the path or query |
| `attack.command_injection` | high | A shell command injection signature in the path or query |
| `attack.template_injection` | high | A template or JNDI injection signature in the path, query, `User-Agent`, or `Referer` |
| `attack.scanner` | warning | The `User-Agent` names a known scanning tool, such as `sqlmap` or `nikto` |
| `attack.credential_stuffing` | high | One client network fails logins for more than `SECURITY_STUFFING_THRESHOLD` distinct emails within `SECURITY_STUFFING_WINDOW_MINUTES` |
| `attack.malicious_upload` | high | A CSV import file is a Windows or ELF executable, or starts with `<?php`, `<?=`, `<%`, or `#!`; the upload is rejected |

- **Thresholds:** `SECURITY_SCAN_THRESHOLD` (default `20`), `SECURITY_SCAN_WINDOW_MINUTES` (`5`), `SECURITY_STUFFING_THRESHOLD` (`10`), and `SECURITY_STUFFING_WINDOW_MINUTES` (`10`). Scan and stuffing use fixed windows and record once per window; a threshold of `0` disables that detector.
- **What is inspected:** only the path, query string, `User-Agent`, and `Referer` of every request (including `404`s and static files), plus the first 8 KiB of a CSV import file. Text markers in an upload count only at the very start of the file (after an optional UTF-8 BOM and whitespace), so a cell may quote code. **Request bodies and form fields are never inspected.** A request records at most one signature event; its metadata lists every rule that matched.
- **What is stored:** at most a 200-character excerpt of the single offending value, never the whole query string, cookies, or `Authorization`. Token-like segments of the request path (24 or more letters, digits, `_`, or `-`) are stored as `{redacted}`; query and `Referer` excerpts are not redacted.
- **No actor on signature events:** detection runs before the session, so signature events have no user, route pattern, or impersonator. `attack.scan` has no user either; its route is the route that served the `404` which crossed the threshold, usually `/{fallback}`.
- **Volume:** each attack kind is capped per client network (IPv4 address or IPv6 `/64`) like other noisy events, regardless of subject.
- **Alerts:** `attack.probe`, `attack.scan`, and `attack.scanner` are constant internet background noise, so they show on the dashboard without spike alerts. `attack.credential_stuffing` and `attack.malicious_upload` alert on the first event in the window; the other attack kinds alert at `SECURITY_SPIKE_THRESHOLD`. Each kind alerts at most once per `SECURITY_SPIKE_WINDOW_MINUTES`, and a threshold of `0` disables all spike alerts.
- **Behind a proxy:** counting and capping are per client IP network. Behind nginx, Caddy, or a load balancer you must configure trusted proxies, or every client shares the proxy's network: ordinary traffic then raises false credential-stuffing and scan events, and one attacker exhausts everyone's cap. List your proxy's addresses or networks in the `with_middleware` closure in `src/app.rs`, such as `middleware.trust_proxies(["10.0.0.0/8"]);`.
- **Searching for payloads:** searching the Security page for payload text (for example `union select` or `${jndi:`) records an attack from your own IP; filter by event kind instead.
- **Limits:** signature matching has false positives and is easy to evade. Treat an event as a lead to investigate, and its absence as no proof of safety.

## What Is Not Covered

Be honest about what this kit cannot protect against on its own:

- **Direct database access outside the application** — queries run through `psql`, SQL clients, database dumps/backups, compromised database credentials, or host/container shell access bypass application middleware, policies, and `security_events` completely.
- **Not a data-loss-prevention ("anti data theft") guarantee** — application-level logging and masking reduce accidental exposure and improve traceability, but they do not prevent a determined attacker or privileged insider with server, network, or database access from reading or exfiltrating data.
- **Infrastructure & operational security** — TLS termination, firewall rules, least-privilege PostgreSQL roles, database-level auditing (e.g., `pgaudit`), backup encryption, secret management, and dependency patching remain your responsibility.

## Production Checklist

Before deploying an application built from this starter kit:

- Set `APP_ENV=production` and `APP_DEBUG=false`.
- Generate a unique `APP_KEY` and never commit `.env`.
- **Never** run the development seeder or keep the default seeded accounts (`admin@example.com`, `test@example.com`, password `password`) in production.
- Configure a real mail transport (e.g., `MAIL_MAILER=resend` and `RESEND_API_KEY`) so verification, password reset, and security spike alerts are delivered.
- Run a queue worker (`queue:work`) so `RecordSecurityEvent` jobs are persisted promptly, and schedule `schedule:run` every minute via cron so spike alerts and retention pruning run.
- Review `SERVER_IDLE_TIMEOUT`, `DB_STICKY`, and trusted proxy headers for your reverse proxy or load balancer setup.
- Have your trusted proxy overwrite `X-Request-Id` if you rely on the request IDs stored in security events.

## Reporting a Vulnerability

- **Starter kit vulnerabilities:** Please report them privately through this repository's [Security tab](https://github.com/RahmatRafiq/laravel-rust-starter-kit/security) (GitHub Security Advisories) rather than opening a public issue.
- **Upstream `laravel-rust` framework vulnerabilities:** Report them to Taylor Otwell at [taylor@laravel.com](mailto:taylor@laravel.com).
