# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + Vue + TypeScript + Tailwind frontend.

## Project Layout

The application is split into feature modules under `src/modules/`, one folder per domain. Each module owns its models (with factories and policies), config section, handlers, jobs, console commands, schedule and routes, and exposes `web_routes` / `api_routes` functions:

- `src/modules/accounts/` — `User`, login/logout, `admin:create`.
- `src/modules/fraud/` — fraud checks (`checks/`: Bitcoin, Ethereum, Tron, websites, phones), reports and their moderation, and the `/verifier` / `/signaler` bot commands (`bot.rs`).
- `src/modules/whales/` — Bitcoin whale alerts: models, block scanning jobs, the schedule, the Mini App, and the `/start` / `/seuil` / `/stop` / `/dernieres` bot commands (`bot.rs`).
- `src/modules/telegram/` — Bot API client, Mini App init-data checks, `Reply`, `telegram:setup`, and the webhook that routes each bot command to its module.

Shared, framework-level code stays at the top:

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — `web.rs`, `api.rs` and `channels.rs` only mount each module's routes, plus fallbacks.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/config/` — Framework configuration sections (module settings live in their module's `config.rs`).
- `database/migrations/` — All migrations, flat (the framework does not scan subfolders); name each after its module, like `..._create_fraud_reports_table.rs`.
- `resources/js/pages/<Module>/` — Inertia Vue pages grouped by module (`Fraud/`, `Whales/`, `Accounts/`); shared components in `resources/js/components/`, module components in `resources/js/components/<module>/`.
- `tests/<module>/main.rs` — One test binary per module, with a file per area; `tests/support/` holds helpers shared through `#[path]`.

Put new features in the module that owns the domain, or in a new `src/modules/<name>/` when they form their own domain.

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
