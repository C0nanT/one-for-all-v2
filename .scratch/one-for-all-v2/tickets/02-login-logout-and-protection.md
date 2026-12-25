# 02: Login, logout, and page protection

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/01-foundation-and-access.md` (overview: `../SPEC.md`)

**What to build:** The operator logs in with email and password, reaches the Dashboard (still empty) or the page they asked for, stays logged in for 30 days without use, and, on log out, the session ceases to exist on the server. Users are created only through SQL.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `01-clean-up-skeleton`

Status: ready-for-human

- [x] A valid login returns to the requested page; without a requested page, it goes to the Dashboard
- [x] An unknown email and a wrong password give identical errors on the same field
- [x] The sixth attempt in one minute, for the same email and source, is blocked even with the right password, and the message says how long to wait
- [x] `$2y$` (v1) and `$2a$` (pgcrypto) hashes allow logging in
- [x] The session is stored in the database and lasts 30 days of inactivity, without the "remember me" cookie; `.env.example` reflects this
- [x] The session cookie is `HttpOnly`, `SameSite=Lax`, and `Secure` when the URL is HTTPS
- [x] Logout deletes the current session on the server and keeps another session of the same user
- [x] A guest on a protected page goes to login; a logged-in user at `/login` goes to the Dashboard
- [x] An operation that changes data without a CSRF token is refused, with a test that turns the protection on if the test environment turns it off
- [x] Changing the password hash in the database drops that user's sessions
- [x] There is no registration route, and no data sent to the pages contains a password or hash
- [x] The README documents the SQL to create a user and to change a password, with made-up data
