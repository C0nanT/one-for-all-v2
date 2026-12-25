# 04: Move accounts payable into a module

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../SPEC.md`

**What to build:** Accounts, payments, notes, the month rules, and the money validation rule live together in one module that follows the transport card pattern. This ticket only moves code; the cleanup is the next one. Until home is moved, the dashboard may still use this module's models directly.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `03-move-transport-card`

Status: ready-for-agent

- [ ] Everything specific to accounts payable on the backend lives in its module, which declares its own routes
- [ ] The month rules and the money validation rule are in this module, not in the shared area
- [ ] The module refers only to itself, the shared area, and the framework
- [ ] The seeder of initial accounts still works
- [ ] The commits contain moves and import changes only, with no rewritten logic
- [ ] Addresses, page data, and messages are unchanged, and no migration was added
- [ ] Existing test assertions are unchanged; only imports may differ
- [ ] All CI commands pass (Rust and frontend)
