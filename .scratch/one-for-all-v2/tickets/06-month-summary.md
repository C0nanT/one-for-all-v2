# 06: Month summary

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-accounts-payable.md` (overview: `../SPEC.md`)

**What to build:** The operator sees how much the household spent in the month and how much each person paid, with amount and proportion bar.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `05-record-payment`

Status: ready-for-human

- [x] The total adds up all of the month's payments, exact to the cent and without mixing months
- [x] The sum per person goes from largest to smallest and ignores payments without a payer
- [x] The percentage is over the sum of the payments with a payer
- [x] A month without payments shows a zero total and no people, without division by zero
- [x] The summary changes together with the list when switching months and when recording a payment
