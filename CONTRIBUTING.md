# Contributing

Thank you for contributing to the Laravel for Rust Starter Kit! Because this project is open source, our priority is clean, maintainable code that is easy for any contributor to read and change.

## Prerequisites

- Rust 1.99 or newer
- Node.js 22.18+ or 24.11+
- PostgreSQL

## Local Setup

```bash
cp .env.example .env            # point DATABASE_URL at your PostgreSQL database
npm install
cargo run -- key:generate
cargo run -- migrate
cargo run -- db:seed
npm run dev
```

## Coding Conventions

Please read [`AGENTS.md`](AGENTS.md) and [`ARCHITECTURE.md`](ARCHITECTURE.md) before opening a PR:

- **Consult the installed framework docs** instead of guessing APIs from Laravel PHP:
  ```bash
  node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs
  ```
- **Keep handlers lean and resource-oriented.** Use focused sub-resource modules (`user_exports.rs`, `impersonations.rs`) instead of adding custom verbs to CRUD handlers.
- **Colocate model, policy, and factory** in the same file under `src/models/`.
- **Do not commit `Cargo.lock`** (the starter kit intentionally tracks only `Cargo.toml`).
- **Stay in scope.** Do not add billing, multi-tenancy, 2FA, or MCP features.
- **Reuse existing UI components** (`DataTable`, `Combobox`, `DatePicker`, `CsvImportDialog`, `ConfirmDialog`, `Sheet`) rather than raw native selects/date inputs.

## Branches & Commits

- Branch from the latest commit on `0.x`.
- Keep commits small, atomic, and grouped by scope using [Conventional Commits](https://www.conventionalcommits.org/) (e.g., `feat(security): ...`, `fix(ui): ...`, `docs(readme): ...`, `test(...): ...`).
- Add feature or unit tests for every behavior change.

## Verification Checklist

Run these before submitting a pull request:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
npm run build:ssr
npm run build:pages
```

## Reporting Bugs or Requesting Features

- Use the issue templates under `.github/ISSUE_TEMPLATE/`.
- For **security vulnerabilities**, please follow [`SECURITY.md`](SECURITY.md) instead of opening a public issue.
