# 07: Reorganize the frontend by module

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../SPEC.md`

**What to build:** Screen components, helpers, and types are grouped by project, mirroring the backend, and generic ones are in a shared area. Pages stay where the framework expects them, with the same names. Every screen looks and works the same.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `06-move-home`

Status: ready-for-agent

- [ ] Components, helpers, and types specific to one project are in the frontend module of the same name
- [ ] The frontend shared area holds only generic interface pieces and what several modules use, and imports no module
- [ ] Pages keep their location and names
- [ ] Each page imports only its own module and the shared area
- [ ] The menu is still one explicit list in the shared layout
- [ ] Every screen was opened and every dialog used once, against a development database and not the real data
- [ ] Existing test assertions are unchanged; only imports may differ
- [ ] All CI commands pass (Rust and frontend)
