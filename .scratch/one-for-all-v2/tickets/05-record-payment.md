# 05: Record payment

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-accounts-payable.md` (overview: `../SPEC.md`)

**What to build:** The operator clicks Pay, enters amount, payer, and month, and the account becomes Paid or No charge, moving down the list.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `04-accounts-of-the-month`

Status: ready-for-human

- [x] A payment on day 15 is saved on day 01 of the month
- [x] A second payment of the account in the same month gives `The period has already been taken.` on the period
- [x] The unique constraint exists in the database, and violating it becomes a validation error, not a 500
- [x] A positive amount without a payer is refused; zero without a payer becomes `paid_zero`; zero with a payer saves the payer
- [x] A missing or negative amount, one with three decimal places, or one above 999,999,999,999.99 is refused; so is an unknown payer
- [x] A missing, empty, or invalid period gives an error on the field and saves nothing
- [x] Paying an unknown or deleted account gives 404
- [x] The list shows those without a payment first, then the others, each group by name
- [x] Money reaches the screen as decimal text, without floating point in the calculations
- [x] Money field: `150050` becomes `R$ 1.500,50`, up to 14 digits
- [x] An empty field blocks submission; typing zero disables the payer and sends it as null
- [x] The form starts with the screen's month and the first user; the years go from 2025 to the greater of the current one and the screen's; in 2025, only from September onward
- [x] The list of payers brings all users by name, with only id, name, and email
