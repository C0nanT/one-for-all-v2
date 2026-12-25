# 04: Accounts of the month

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-accounts-payable.md` (overview: `../SPEC.md`)

**What to build:** The operator opens Accounts payable on the previous month, sees all accounts as unpaid, navigates between months, and creates a new account, which appears in all of them.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `03-layout-menu-theme-notices`

Status: ready-for-human

- [x] Without a period, it opens the previous month in `America/Sao_Paulo`, never before 09/2025; January goes back to December
- [x] Between 9 p.m. and midnight in Brasília, on the last day of the month, the month is still Brasília's
- [x] `2026-02`, `2026-02-15`, and `01-02-2026` lead to February; the screens use only `YYYY-MM`
- [x] An invalid period on the page gives 422
- [x] The month is in the address and survives a reload; the month name appears in Portuguese
- [x] Previous month button disabled at 09/2025; the server doesn't refuse earlier months; no limit for the future
- [x] Creating an account requires a name of up to 80 characters and accepts a repeated name
- [x] Accounts ordered by name and then by id, with status Unpaid
- [x] The accounts table already has soft deletion, and the listing ignores deleted ones
- [x] The seeder of the spec's 13 accounts creates only the missing ones and doesn't run by default on an imported database
- [x] The period reader and the current month calculation are single and reusable by the next tickets
