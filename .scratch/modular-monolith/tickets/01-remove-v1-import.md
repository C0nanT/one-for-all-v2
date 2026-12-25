# 01: Remove the v1 import

> **Difficulty:** Light: **suggested model:** Haiku (Claude Code) / claude-4.5-haiku-thinking (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../SPEC.md`

**What to build:** The switch to v2 is done, so the import code leaves the project and nobody can run it against the live database. The real environment file, the v1 database, and its backup are not touched. This replaces ticket 18 of the original spec.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** None (can start immediately)

Status: ready-for-human

- [x] The import command, the second database connection, the v1 configuration, the v1 variables in the example environment, and the test overrides for them are gone
- [x] The import tests and fixtures are gone, along with any dependency used only by the import
- [x] Login still accepts password hashes created by v1, and its tests remain
- [x] The seeder of initial accounts remains
- [x] The pending-work list no longer asks for the command's removal, and ticket 18 of the original spec is marked as replaced by this one
- [x] All CI commands pass (Rust and frontend)
