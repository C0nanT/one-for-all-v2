# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

The code is organized by project: each one is a module that owns its routes, handlers, models, rules, configuration, and integrations.

- `src/modules/<name>/` — One module. `mod.rs` is its root: the public interface.
- `src/shared/` — Shared area: the user model, today's date in Brasília, and the Inertia middleware.
- `src/routes/web.rs` — Root route file: applies the login protection and joins the routes each module declares.
- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/config/` — Application-wide configuration structs (database, session).
- `src/testing.rs` — Application used by the tests, with its environment overrides.
- `database/migrations/` — The single migration history of all modules.
- `database/seeders/` — Database seeders.
- `resources/js/pages/` — Inertia React page components.
- `resources/js/modules/<name>/` — Components, helpers, and types of one module, named like the Rust module in kebab case (`transport_card` → `transport-card`).
- `resources/js/shared/` — Shared UI: `layouts/`, `components/` (`Button`, `Field`, `Dialog`, `ConfirmDialog`), and `lib/`. Notices come from `inertia::flash("success" | "error", ..)` or `toast()` in `resources/js/shared/lib/toast.ts`.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Modules

`tests/module_boundaries.rs` enforces the dependency rules in Rust and in the frontend, for new modules too. Run it alone with `cargo test --test module_boundaries`; it needs no database.

- A module depends only on itself, the shared area, and the framework. The shared area never depends on a module.
- `home` is the one exception, because of the dashboard: it may also use what another module exposes at its root (`accounts_payable::default_month_standing()`), importing it by name.
- `src/app.rs`, `src/routes/`, `src/modules/mod.rs`, and the seeders connect the modules, so they may refer to any of them. Modules and the shared area never refer back to them.
- A page follows the rules of the module whose Rust code renders it, by the name in `inertia::render("PageName", ..)`; write that name as a literal. A page that no module renders, such as `Error`, is generic and may use only the shared area.
- Keep items private unless the module's root or the tests need them.

Code belongs in the shared area only when two or more modules use it, or the whole application does: application-wide wiring (the Inertia middleware, the layout, the notices) and generic interface pieces. Otherwise it stays in the module that uses it.

The boundary test cannot see the database, so check these in review:

- A module's tables have no foreign keys to another module's tables. Foreign keys to `users` are allowed.
- A module queries only its own tables and `users`, raw SQL included.

To add a module:

1. Create `src/modules/<name>/` with `mod.rs`, `routes.rs`, and what it needs of `handlers/`, `models/`, and the rest, and declare it in `src/modules/mod.rs`.
2. Join its routes in `src/routes/web.rs`, inside the login protection.
3. Add its pages to `resources/js/pages/`, and their components and types to `resources/js/modules/<name>/`.
4. Add its address to the menu, the explicit list in `resources/js/shared/layouts/AppLayout.tsx`.
5. Add its migrations to `database/migrations/` and its feature tests to `tests/`.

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
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—put new code in the module it belongs to, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler file rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `ai-sdk` — AI agents, tools, structured output, streaming chat, conversations, embeddings, media generation, classification, and AI fakes.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
