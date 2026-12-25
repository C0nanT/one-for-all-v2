# 01: Clean up the skeleton

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/01-foundation-and-access.md` (overview: `../SPEC.md`)

**What to build:** The project starts with only what One-for-All will use. The welcome page, the version route, the example channel, command, and middleware, and the Redis and SQS drivers are removed. A newly created database has no user with a known password. Errors show a clear page, and the health check stays public.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** None (can start immediately)

Status: ready-for-human

- [x] No example code from the skeleton remains, nor the tests that covered it
- [x] Redis, SQS, and the queue process are not needed to run the development environment
- [x] The default seeder doesn't create a user
- [x] A missing page shows the common error page, with status 404 and no technical detail
- [x] The health check responds without login, with a test
- [x] The CI commands pass locally: formatting, clippy without warnings, tests, typecheck, check, and frontend build
