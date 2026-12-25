# 15: Import users, accounts, payments, and notes

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/04-v1-import.md` (overview: `../SPEC.md`)

**What to build:** A command reads the v1 database and fills the empty v2 with users, accounts, payments, and notes. It can be simulated, writes all or nothing, and shows a summary comparable with v1. Cards are left for the next ticket.

**Seams:**

- Direct execution of the import command, with real PostgreSQL
- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `09-notes`

Status: ready-for-human

- [x] Test isolation with two connections was verified in the documentation before writing them
- [x] Source read through `V1_DATABASE_URL`, in read-only mode
- [x] Ids, amounts, periods, soft deletions, and creation and update dates equal to the source's
- [x] An imported user logs in with the old password
- [x] The total of a month with a deleted account equals the source's
- [x] A non-empty destination is refused without writing anything
- [x] The simulation does the checks and writes nothing
- [x] A failure midway or a divergence in the summary undoes everything and returns an error code
- [x] A payment not on day 01 interrupts and reports the id; a soft-deleted payment is ignored and reported
- [x] The summary has counts per table and the total of payments per month in both databases
- [x] Creating a record after the import works in all tables, including those left empty
- [x] The output contains no password or hash
