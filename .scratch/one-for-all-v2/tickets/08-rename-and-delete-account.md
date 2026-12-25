# 08: Rename and delete account

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-accounts-payable.md` (overview: `../SPEC.md`)

**What to build:** The operator renames an account or deletes it with confirmation. The account disappears from the list, but the history of amounts doesn't change.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `06-month-summary`

Status: ready-for-human

- [x] Renaming requires a name of up to 80 characters and keeps payments and status
- [x] Deleting asks for confirmation and is a soft deletion
- [x] A deleted account disappears from every month, and its payments stay in the total and in the sum per person
- [x] Renaming, paying, or deleting a deleted account again gives 404
