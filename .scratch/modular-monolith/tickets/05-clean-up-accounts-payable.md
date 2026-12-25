# 05: Clean up accounts payable

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../SPEC.md`

**What to build:** The accounts handler is lean, and the rules about deleted records are each written once. The operator sees the same accounts, totals, shares, and notes.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `04-move-accounts-payable`

Status: ready-for-agent

- [ ] The month's summary is its own unit in the module, separate from request handling
- [ ] Accounts and notes each have one definition of "active", used by every query and validation rule in the module that filters deleted records
- [ ] The filter is explicit, not global: notes of deleted accounts still appear, and a note may stay on its deleted account
- [ ] The check that answers 404 for a deleted account before validation is written once and used by both account and payment requests
- [ ] No unit tests were added for the summary
- [ ] Existing test assertions are unchanged; only imports may differ
- [ ] All CI commands pass (Rust and frontend)
