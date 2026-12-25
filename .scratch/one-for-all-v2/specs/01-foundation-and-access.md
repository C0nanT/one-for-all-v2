# Spec 01: Foundation and access

Order: this is the first one. Specs 02, 03, and 04 depend on it.

## Problem Statement

One-for-All v1 is split into a Laravel PHP backend and a Vue frontend, even though it has a single operator. Registration is open to anyone, the log out button does not end the session on the server, the token never expires, and login accepts unlimited attempts. The v2 project today is just the Laravel for Rust skeleton, with a welcome page and none of the system's features.

## Solution

A single monolith in Laravel for Rust, with Inertia and React screens. The operator logs in with email and password, stays logged in for up to 30 days without use, and, on log out, the session is deleted on the server. There is no registration: users are created directly in the database. The base includes layout, menu, theme, notices, and error handling, ready for the modules of specs 02 and 03.

## User Stories

### Logging in and out

1. As an operator, I want to log in with email and password, to access the system.
2. As an operator, I want to see the error in the form itself when my login is wrong, to fix it without leaving the screen.
3. As an operator, I want an unknown email and a wrong password to give the same response, so that nobody finds out which emails exist.
4. As an operator, I want repeated login attempts to be limited, to make my password harder to discover.
5. As an operator, I want to be told how long to wait when I hit the limit, to know when to try again.
6. As an operator, I want to stay logged in when I reload the page or reopen the browser, so I don't type the password every time.
7. As an operator, I want the session to expire after 30 days without use, so that a forgotten device doesn't stay logged in forever.
8. As an operator, I want logging out to delete the session on the server, so that a copy of the cookie stops working.
9. As an operator, I want logging out on one device to keep the others logged in, so I don't have to log in again on all of them.
10. As an operator, I want to be taken to the page I asked for after logging in, to continue where I left off.
11. As an operator, I want to go to the Dashboard if I open the login screen while logged in, so I don't see a useless form.
12. As an operator, I want to return to the login screen when my session is no longer valid, to understand that I need to log in again.

### Users

13. As an operator, I want no registration screen or route to exist, so that nobody creates an account on their own.
14. As an operator, I want to create users through SQL and be able to log in with them, to control access.
15. As an operator, I want to change a password through SQL and drop that user's old sessions, to revoke access.
16. As an operator, I want people who don't use the system to be users too, to choose them as payer or note author.

### Navigation and appearance

17. As an operator, I want a menu with Dashboard, Accounts payable, Transport card, theme, and log out, to reach everything from any screen.
18. As an operator, I want to use the system on my phone and computer, to check it wherever I am.
19. As an operator, I want to switch between light and dark themes and have the choice remembered, to use the one I like.
20. As an operator, I want the first visit to follow my system's theme, so I don't need to configure it.
21. As an operator, I want temporary success and error notices, to know the result of each action.
22. As an operator, I want the button to be disabled while the action is in progress, so I don't submit twice.
23. As an operator, I want clear error pages without technical detail, to know what happened without exposing the system.

### Operations

24. As a maintainer, I want a public health check, to monitor the system.
25. As a maintainer, I want the CI to run formatting, lint, tests, typecheck, and build, so I don't break the project without noticing.
26. As a maintainer, I want a newly created database to have no user with a known password, so I don't leave a way in.

## Implementation Decisions

### Architecture

- A single process serves screens and rules, with PostgreSQL. No public API, CORS, JWT, Redis, SQS, queue, or scheduled task.
- Operations are Inertia pages and forms. JSON is an exception, used only for the balance lookup (spec 03).
- Organized by resource, as the project conventions require: lean handlers with standard verbs, and sub-resources instead of custom verbs.
- Remove what won't be used from the skeleton: welcome page, version route, example channel and middleware, example command, and the Redis and SQS drivers.
- Before using any framework API, read the documentation of the installed version (0.5).

### Authentication

- Use the framework's native session, with the database driver. This **replaces** the mapping's "opaque token with hash" decision and makes the v1 token table unnecessary.
- Duration: 30 days of inactivity, set in the session lifetime. **Do not** use the "remember me" cookie: it is shared between devices, and a copy would remain valid after logging out of a single device.
- The session identifier is stored as plain text in the database, but the cookie is encrypted with the application key. Reading the database is not enough to forge a session.
- Cookie `HttpOnly`, `SameSite=Lax`, and `Secure` when the application URL is HTTPS.
- Native CSRF protection on every operation that changes data.
- Login: email required and valid, password required. No `device_name`.
- Limit of 5 attempts per minute per combination of email and source network, with the login attempt's native feature.
- Logout ends only the current device.
- The return after login uses the destination the framework stores in the session, not a `redirect` parameter in the URL. This eliminates redirects to outside sites.
- A guest on a protected page goes to login. A call that expects JSON gets 401.
- "Session expired" notice: show it when an action fails because of an expired session or CSRF token. A guest simply opening a page goes to login without a notice.

### Users

- The skeleton's users table is already enough: name, unique email, bcrypt password with cost 12.
- `$2y$` (v1) and `$2a$` (pgcrypto) hashes are accepted by the framework.
- Changing the password in the database already invalidates that user's sessions, since the session stores a fingerprint of the hash. There is no need to delete sessions by hand.
- List of users for selection: id, name, and email, ordered by name, complete. It never exposes the password or remember token. It is provided as data to the pages that need it, without a route of its own.
- The project README documents the SQL to create a user and to change a password, with a made-up password.
- The default seeder no longer creates the test user, which today is born with a known password.

### Cross-cutting rules

- Input: text is trimmed, except passwords; empty text becomes null. This is the framework's default.
- Validation accumulates all errors, by field, with the standard mechanism of the framework and Inertia. This is the only form error format.
- 404, 405, and 500 errors use the common error page. Debug mode only in the local environment.
- Money: exact decimal on the server, `decimal(15,2)` in the database, **decimal text** (`"1500.50"`) in the data sent to the screens. Never floating point in calculations.
- Instants are stored in UTC. "Today" and "current month" are calculated in `America/Sao_Paulo`, from the framework's clock, so the tests control time.
- Interface in English, with month names in Portuguese. Currency `R$ 1.234,56`. Same as v1.

### Screens

- Routes: login at `/login`, Dashboard at `/`, accounts at `/accounts-payable`, cards at `/transport-card`.
- This spec delivers the Dashboard as an empty authenticated page. Spec 02 fills in the content.
- Authenticated layout with a sidebar, collapsible on small screens.
- Reuse the v1 light and dark palettes. The components are rewritten in React, without porting Vue code.
- Theme in `localStorage`, key `theme`, applied before the first paint so it doesn't flash.
- Temporary notices use Inertia's flash feature.

## Testing Decisions

- A good test makes a real request and checks what is seen from outside: response, redirect, Inertia page and data, and database state. It doesn't test internal functions or the framework itself.
- **Agreed seam:** HTTP feature tests against the full application, with real PostgreSQL isolated per test. It is this spec's only test point.
- Screens rely on typecheck, lint, build, and manual checking. No browser tests.
- Precedent: the skeleton's two HTTP tests. The welcome and version ones leave together with their routes.
- Required cases:
  - a valid login gets in and returns to the requested page; without a requested page, it goes to the Dashboard;
  - an unknown email and a wrong password give identical errors on the same field;
  - the sixth attempt in one minute is blocked, even with the right password;
  - a `$2y$` hash and a `$2a$` hash allow logging in;
  - a guest on each protected page goes to login;
  - a logged-in user at `/login` goes to the Dashboard;
  - logout ends the current session and keeps another session of the same user;
  - there is no registration route;
  - an operation that changes data without a CSRF token is refused (check in the documentation whether the test environment turns this protection off);
  - no data sent to the pages contains a password or hash;
  - the health check responds without login.
- Manual check: session after closing the browser, theme on the first visit, theme without flashing, menu on a phone.

## Out of Scope

- Creating, editing, and deleting users through the system, password recovery, and email verification.
- Roles, permissions, and record ownership.
- List of connected devices.
- Accounts, notes, and Dashboard content (spec 02), cards (spec 03), import (spec 04).
- Production deployment and public domain.

## Further Notes

- The v2 folder is not a git repository yet. It is best to initialize it before implementing, to have history and let the existing CI run.
- The v2 `.env` points to the machine's shared PostgreSQL 18, database `one_for_all`. The v1 PostgreSQL uses the same port 5432, so the two can't run together without changing a port.
- Source: v1 functional mapping, sections 2, 3, 5, 6, 9.1, 9.2, 10, and 11 (items 1, 2, 3, 4, 9, and 17).
