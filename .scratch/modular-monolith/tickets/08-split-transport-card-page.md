# 08: Split the transport card page

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../SPEC.md`

**What to build:** The transport card page is made of focused components inside its frontend module. Listing, adding, editing, deleting, and checking a balance work the same.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `07-reorganize-frontend`

Status: ready-for-human

- [x] The page composes the screen, and the card list, form, and balance each have a focused component
- [x] The balance's loading, refresh, and error states behave as before
- [x] Adding, editing, deleting, and looking up a balance were each tried once, against a development database and not the real data
- [x] Existing test assertions are unchanged; only imports may differ
- [x] All CI commands pass (Rust and frontend)
