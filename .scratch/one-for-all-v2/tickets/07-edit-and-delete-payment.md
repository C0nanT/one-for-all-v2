# 07: Edit and delete payment

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-accounts-payable.md` (overview: `../SPEC.md`)

**What to build:** The operator corrects the amount, payer, or month of a payment, or deletes it so the account goes back to unpaid.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `05-record-payment`

Status: ready-for-human

- [x] The edit form opens filled in and sends all fields, with the same validations as recording
- [x] Saving while keeping the month works; moving to a month occupied by the same account gives an error on the period
- [x] Changing the amount to zero allows removing the payer
- [x] A payment accessed through another account gives 404, on edit and on delete; so does a deleted account
- [x] Deleting asks for confirmation and deletes the record for good
- [x] After deleting, the account goes back to Unpaid and accepts a new payment in the same month
- [x] List and summary reflect the change, without leaving the screen's month
