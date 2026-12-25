# Spec: Modular monolith

Status: ready-for-agent

## Problem Statement

One-for-All will grow into several small projects that share a login and a menu but are mostly unrelated to each other. Today the code is organized by kind (handlers, models, routes, services), so each project is spread over many folders, and nothing stops one from reaching into another. Every new project makes this worse.

There are also known rough spots. The accounts payable handler mixes CRUD, view data, note queries, and the month's calculation. The "not deleted" filter is repeated by hand in each query. The deleted-account check is written twice. The transport card page is too long. And the v1 import code is still here, although the switch is done and v2 is the only application in use.

## Solution

Keep one application, one deployment, and one database, and organize the code by project: each one becomes a module that owns its routes, handlers, models, rules, and integrations. Code used by more than one module lives in a small shared area. An automatic test fails when a module depends on another.

The import code is removed, and the known rough spots are fixed along the way. Nothing changes for the operator: same addresses, screens, messages, and data.

## User Stories

### Operator

1. As the operator, I want every address to keep working, so that my bookmarks and habits still hold.
2. As the operator, I want login, logout, and session expiry to behave as they do now, so that access is not disrupted.
3. As the operator, I want the accounts of the month, with their statuses and order, to stay the same, so that I can trust what I see.
4. As the operator, I want the month's total and each person's share to stay the same, so that the split remains correct.
5. As the operator, I want to create, rename, and delete accounts as before, so that my routine does not change.
6. As the operator, I want to record, edit, and delete payments as before, so that the history stays right.
7. As the operator, I want to write, edit, and delete notes as before, including notes on accounts deleted later, so that no context is lost.
8. As the operator, I want a deleted account or note to keep answering "not found", so that I cannot change it by mistake.
9. As the operator, I want the dashboard to show the same counts, so that I know what is left to pay.
10. As the operator, I want to manage transport cards as before, so that my registrations stay usable.
11. As the operator, I want the card balance to keep its daily cache, refresh, and error messages, so that lookups stay fast and clear.
12. As the operator, I want the menu, theme, and notices to stay the same, so that the application feels like one product.
13. As the operator, I want my existing data left untouched, so that the refactoring carries no risk to it.
14. As the operator, I want the v1 import command gone, so that nobody can run it against the live database.

### Developer

15. As a developer, I want everything about one project in one module, so that I can understand it without searching the whole codebase.
16. As a developer, I want to add a project by adding a module and connecting its routes and menu entry, so that existing projects are not touched.
17. As a developer, I want to delete a project by removing its module, its connections, and its tables, so that experiments are cheap.
18. As a developer, I want CI to fail when a module depends on another, so that the boundary does not erode.
19. As a developer, I want that failure to name the file and the forbidden dependency, so that I can fix it quickly.
20. As a developer, I want each module to expose a small public interface, so that I know what the dashboard may use.
21. As a developer, I want shared code to be only what two or more modules use, so that it does not become a dumping ground.
22. As a developer, I want the month's calculation separate from the request handling, so that each can be read alone.
23. As a developer, I want one definition of "active" for accounts and one for notes, so that a query is less likely to include deleted records.
24. As a developer, I want the deleted-account check written once, so that its behavior cannot diverge between requests.
25. As a developer, I want the transport card page split into focused components, so that it is easier to change.
26. As a developer, I want each module's screen components and types grouped together, so that the frontend mirrors the backend.
27. As a developer or coding agent, I want the project instructions to describe the modules and their rules, so that new code lands in the right place.
28. As a reviewer, I want moves separated from rewrites, so that I can check each change with confidence.

## Implementation Decisions

### Structure

- The application stays a single crate, with one deployment and one PostgreSQL database. Modules are plain Rust modules.
- There are three modules:
  - **Home**: login, logout, session-expiry handling, and the dashboard.
  - **Accounts payable**: accounts, payments, notes, the month's summary, and the month (period) rules.
  - **Transport card**: cards, daily balances, and the Tacom client with its configuration.
- The **shared** area holds the user model, today's date in Brasília, and the Inertia middleware. The month rules and the money validation rule belong to accounts payable, their only user.
- Application-wide configuration (database, session) and the application setup stay outside the modules. The setup, the root route file, and the seeders connect the modules, so they may refer to any of them.
- Each module declares its own routes. The root route file only applies the login protection and joins them.
- Within a module, keep the current patterns: resource handlers, typed inputs, models used directly, and a policy or factory beside its model. No repositories, interfaces, events between modules, or plugin registry.

### Boundaries

- A module depends only on itself, the shared area, and the framework. The shared area never depends on a module.
- Home is the one exception: it may use what another module exposes at its root, and nothing deeper.
- Accounts payable exposes one operation for the dashboard, returning the default month and its paid, unpaid, and no-charge counts. Home no longer queries accounts or payments itself. The current counting rule, including payments of deleted accounts, is preserved.
- Items are private unless the module's root or the tests need them. Because tests are separate crates, some models and handlers must stay public; the boundary test covers what the compiler then cannot.
- Tables do not have foreign keys to another module's tables. Foreign keys to users are allowed. Migrations stay in the single existing history.

### Cleanup within the modules

- The month's summary (total and share per person) moves out of the accounts handler into its own unit in the module.
- Accounts and notes each get one definition of "active", used by every query and validation rule that filters deleted records. It stays explicit, not an automatic global filter, because deleted accounts are still needed for notes and dashboard counts.
- The check that answers 404 for a deleted account, before validation, is written once and used by both account and payment requests.

### Frontend

- Pages stay where the framework expects them and keep their names, so the page names sent by the server do not change.
- Components, helpers, and types that belong to one project move to a frontend module of the same name. Generic ones (buttons, fields, dialogs, icons, layout, notices, theme, and formatting used by several modules) move to a shared area.
- A page follows the same boundary rules as the module it belongs to.
- The transport card page is split into focused components inside its module.
- The menu stays one explicit list in the shared layout. It holds addresses only and imports no module.

### Import removal

- Remove the import command, the second database connection, the v1 configuration and environment variables, the test overrides for them, the import tests and fixtures, and any dependency used only by them.
- Keep the support for password hashes created by v1, and its tests: imported users may still have them.
- Keep the seeder of initial accounts.
- This replaces ticket 18 of the original spec. Update the pending-work list accordingly.

### Order

1. Remove the import code.
2. Move transport card, the most isolated module, together with the shared code it needs.
3. Move accounts payable, then do its cleanup in separate commits.
4. Move home and connect it to the accounts payable public interface.
5. Reorganize the frontend, then split the transport card page.
6. Add the boundary test and update the project instructions.

Each step leaves the application working and passes all CI commands. Moves and rewrites go in separate commits.

### Contracts that must not change

- Addresses, HTTP methods, status codes, redirects, page names, page data, validation messages, and notices.
- The database schema: this work has no migrations.
- The Tacom requests, and the rule that its errors never log card data.

## Testing Decisions

- A good test checks only behavior seen from outside. The existing tests are the safety net: their imports may change, but their assertions may not. A changed assertion means changed behavior and must be treated as a defect.
- Agreed seams:
  - HTTP feature tests against the full application, with real PostgreSQL isolated per test (existing);
  - Tacom simulated by the framework's fake HTTP client (existing);
  - a boundary test that reads the source files and checks dependencies between modules (new).
- The boundary test covers the Rust modules and the frontend modules, including pages. It checks that:
  - no module refers to another, except home using another module's root;
  - the shared area refers to no module;
  - each failure names the file and the forbidden dependency;
  - modules added later are covered without editing the test.
- The boundary test must itself be shown to catch a violation, using sample source text for each rule. Otherwise it could pass by finding nothing.
- The summary gets no unit tests of its own: the HTTP summary tests already cover it.
- All three modules are covered by the existing tests for sessions, session expiry, navigation, dashboard, accounts, payments, summary, notes, cards, and balances. The import tests are removed with the command.
- Frontend changes have no automated behavior tests. They are checked by the type check, lint, and build, plus opening each screen and using each dialog once.

## Out of Scope

- New projects, screens, or features, and any visual change.
- Separate crates, services, databases, or schemas per module.
- Permissions per user or per module: any logged-in user still has full access.
- Database changes, including foreign keys and table names.
- Communication between modules beyond the dashboard's use of accounts payable.
- The pending responsiveness review and the change of the weak v1 passwords, which stay on the pending-work list.
- Deleting the v1 database, its backup, or its application key.

## Further Notes

- Before removing `APP_KEY_V1` from the real environment, the operator should confirm that the key is stored outside the project. Without it, the card passwords in the v1 backup cannot be read. The repository work does not touch the real environment file.
- The boundary test reads references in source code. It does not detect a module querying another's table by name in raw SQL, or a foreign key between modules; those rules are checked in review.
- If a future project needs its own deployment, scaling, or public access, consider a separate application instead of a module.
