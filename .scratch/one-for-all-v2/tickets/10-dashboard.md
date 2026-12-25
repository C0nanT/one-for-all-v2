# 10: Dashboard

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-accounts-payable.md` (overview: `../SPEC.md`)

**What to build:** On logging in, the operator sees a donut chart with the previous month's accounts that are paid, unpaid, and without charge, and clicks to go to Accounts payable.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `08-rename-and-delete-account`

Status: ready-for-human

- [x] Uses the previous month with the same calculation as the accounts screen, never before 09/2025
- [x] Without deleted accounts, the sum of the three numbers equals the total of accounts
- [x] A deleted account with a payment counts as paid or no charge and leaves the total of active ones; unpaid is never negative
- [x] The sum appears in the center, and the legend has the name and number of each slice
- [x] Clicking goes to Accounts payable
- [x] Without accounts in the period, it shows a message instead of the chart
- [x] Readable in both themes, by manual check
