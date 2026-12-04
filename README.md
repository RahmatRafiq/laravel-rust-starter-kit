# Laravel for Rust Starter Kit

A community starter kit for [Laravel for Rust](https://laravel.com/rust) with authentication, email verification, roles and permissions, user management, and a posts CRUD demo, on an Inertia + React + TypeScript + Tailwind + shadcn/ui frontend. It is not an official Laravel project.

**Website:** https://rahmatrafiq.github.io/laravel-rust-starter-kit/

![Welcome page](.github/screenshots/welcome.webp)

## About This Starter Kit

This starter kit builds on the official Laravel for Rust skeleton with an Inertia + React + TypeScript + Tailwind frontend and the pieces most applications need on day one:

- **Authentication** — registration, login (rate limited), logout, password reset (rate limited), and email verification. Unverified users can still reach their settings to fix a mistyped address.
- **Settings** — profile, password, account deletion, and a light, dark, or system appearance.
- **Users** — create, edit, and delete accounts. New users receive a link to set their own password, so administrators never know it.
- **Roles & permissions** — role management, role assignment from the Users table, and policy-based checks backed by permissions loaded once per request. Non-admins can only grant permissions they already hold, and the last administrator can never be removed.
- **Posts demo** — posts with drafts, a preview sheet, soft delete, restore, and permanent delete (a daily scheduled task empties posts trashed more than 30 days ago), plus categories you can create inline from the post form. Both live under one Posts section with its own sub-navigation.
- **UI** — shadcn/ui components, toast notifications, confirm dialogs, a searchable combobox with inline create, and a reusable `DataTable` with server-side pagination, search, and sorting, plus column visibility and expandable rows.

![Users table with inline role assignment](.github/screenshots/users.webp)

### Requirements

- Rust 1.99 or newer
- Node.js 22.18+ or 24.11+
- PostgreSQL

### Getting Started

```bash
cp .env.example .env            # then point DATABASE_URL at your PostgreSQL database
npm install
cargo run -- key:generate
cargo run -- migrate            # offers to create the database if it doesn't exist
cargo run -- db:seed
npm run dev                     # server, queue worker, and Vite together
```

Then open `http://localhost:8000`. If you have the `laravel` CLI installed, `laravel <command>` is equivalent to `cargo run -- <command>`.

### Seeded Accounts

`db:seed` creates these accounts, both with the password `password`:

| Email | Role |
| --- | --- |
| `admin@example.com` | `admin` — every permission |
| `test@example.com` | `member` — no extra permissions |

It also creates an `editor` role with `roles.view` and `posts.manage`, which no seeded account holds.

> **Warning:** these credentials are for local development only. Never run the seeder against a production database.

### Email

Verification, password reset, and password setup links are sent by email. Locally, `MAIL_MAILER=log` writes each email, link included, to the application log shown by `npm run dev`, so no mail server is needed. The seeded accounts are already verified, and administrators can tick **Mark email as verified** when creating a user. In production, the shortest path to real email is [Resend](https://resend.com): set `MAIL_MAILER=resend` and `RESEND_API_KEY`.

### Permissions

The seeder defines the following permissions. Users with the `admin` role pass every check.

| Permission | Allows |
| --- | --- |
| `roles.view` | Viewing roles and permissions |
| `roles.manage` | Creating, updating, and deleting roles |
| `users.manage` | Creating, updating, and deleting users. Only administrators may change other administrators, and nobody can delete their own account from the Users page |
| `users.manage_roles` | Assigning roles to users |
| `posts.manage` | Seeing other users' drafts and trashed posts, and editing, trashing, and restoring any post |
| `posts.force_delete` | Permanently deleting trashed posts |

### Development

| Task | Command |
| --- | --- |
| Run tests | `cargo test` |
| Lint / format Rust | `cargo clippy --all-targets` / `cargo fmt` |
| Typecheck frontend | `npm run types:check` |
| Lint / format frontend | `npm run check` / `npm run check:fix` |
| Build assets | `npm run build` |
| Run the scheduler locally | `cargo run -- schedule:work` |
| Build the static landing page | `npm run build:pages` (deployed to GitHub Pages on every push to `0.x`) |

`npm run dev` doesn't run the scheduler. In production, add a cron entry that runs `schedule:run` every minute, as the [scheduling docs](https://laravel.com/rust/docs/scheduling) describe.

See [`AGENTS.md`](AGENTS.md) for the project layout and coding conventions.

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

If you discover a security vulnerability in this starter kit, please report it privately through this repository's [Security tab](https://github.com/RahmatRafiq/laravel-rust-starter-kit/security) rather than opening a public issue. Vulnerabilities in Laravel for Rust itself should go to Taylor Otwell at [taylor@laravel.com](mailto:taylor@laravel.com).

## License

This starter kit, like Laravel for Rust, is open-sourced software licensed under the [MIT license](LICENSE.md).
