# 07: Reorganize the frontend by module

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../SPEC.md`

**What to build:** Screen components, helpers, and types are grouped by project, mirroring the backend, and generic ones are in a shared area. Pages stay where the framework expects them, with the same names. Every screen looks and works the same.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `06-move-home`

Status: ready-for-human

- [x] Components, helpers, and types specific to one project are in the frontend module of the same name
- [x] The frontend shared area holds only generic interface pieces and what several modules use, and imports no module
- [x] Pages keep their location and names
- [x] Each page imports only its own module and the shared area
- [x] The menu is still one explicit list in the shared layout
- [x] Every screen was opened and every dialog used once, against a development database and not the real data
- [x] Existing test assertions are unchanged; only imports may differ
- [x] All CI commands pass (Rust and frontend)
