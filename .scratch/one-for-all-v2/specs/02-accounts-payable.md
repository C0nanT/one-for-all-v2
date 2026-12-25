# Spec 02: Accounts payable and Dashboard

Order: depends on spec 01.

## Problem Statement

Every month the operator settles the household expenses: how much each account was, who paid, and what is still open. In v1 this works, but a payment recorded by mistake can't be deleted, accounts can't be renamed or removed from the screen, leaving the amount blank records "no charge" unintentionally, and invalid periods cause an internal error or are saved to the wrong month.

## Solution

A monthly screen with the recurring accounts, the status of each one, the total, the split per person, and the one-off notes. The operator records, corrects, and deletes payments, and manages accounts and notes in the same place. The Dashboard summarizes the month that closed in a chart. The v1 rules are kept and the known defects are fixed.

## User Stories

### Month

1. As an operator, I want the screen to open on the previous month, to settle the month that just closed.
2. As an operator, I want to move forward and back between months, to look at other periods.
3. As an operator, I want accounts, summary, and notes to change together when I switch months, so I never see mixed data.
4. As an operator, I want the month to be in the page address, to reload or save the link without losing my place.
5. As an operator, I want navigation to stop at September 2025, so I don't go through unused months.
6. As an operator, I want to see the month name in Portuguese, to recognize it quickly.

### Accounts

7. As an operator, I want to create an account with only a name, to track a new expense.
8. As an operator, I want the account to appear in every month by itself, so I don't recreate it.
9. As an operator, I want to rename an account, to correct or update the name.
10. As an operator, I want to delete an account I no longer use, to clean up the list.
11. As an operator, I want to confirm before deleting an account, so I don't remove it unintentionally.
12. As an operator, I want payments of a deleted account to stay in the total, so the history doesn't change.
13. As an operator, I want to see unpaid accounts first, in alphabetical order, to know what is missing.
14. As an operator, I want to see the status, amount, payer, and period of each account, to check everything at once.

### Payments

15. As an operator, I want to record the amount, payer, and month of a payment, to settle the account.
16. As an operator, I want the month to come filled in with the one on screen, to type less.
17. As an operator, I want to type only digits and see the amount in reais, so I don't worry about the decimal comma.
18. As an operator, I want to record that there was no charge in the month, to tell it apart from "not paid yet".
19. As an operator, I want a blank amount to be refused, so I don't record "no charge" by mistake.
20. As an operator, I want the payer to be required when there is an amount, so the split is correct.
21. As an operator, I want to choose anyone as the payer, to record what someone else paid.
22. As an operator, I want to be told if the account already has a payment in that month, so I don't duplicate it.
23. As an operator, I want to edit the amount, payer, and month, to correct a mistake.
24. As an operator, I want to delete a payment with confirmation, so the account goes back to unpaid.
25. As an operator, I want to record the payment again after deleting it, to redo the entry.

### Summary

26. As an operator, I want to see the month's total, to know how much the household spent.
27. As an operator, I want to see how much each person paid and the proportion, to settle up between us.
28. As an operator, I want the sum to be exact to the cent, to trust the number.

### Notes

29. As an operator, I want to note a one-off expense with text, account, amount, date, and author, to remember it later.
30. As an operator, I want to choose the note's author, to record it on someone else's behalf.
31. As an operator, I want to see the month's notes, newest to oldest, to review the expenses.
32. As an operator, I want to edit and delete notes, to keep them correct.
33. As an operator, I want notes not to change the month's total, so the expense isn't counted twice.
34. As an operator, I want to keep seeing notes of deleted accounts, so I don't lose history.
35. As an operator, I want to be prevented from creating a note on a deleted account, so I don't generate a meaningless record.

### Dashboard

36. As an operator, I want to see how many of the previous month's accounts are paid, unpaid, and without charge, to know the situation when I log in.
37. As an operator, I want to click the summary and go to Accounts payable, to resolve what is missing.
38. As an operator, I want a clear message when there are no accounts, so I don't see an empty chart.

## Implementation Decisions

### Data

- **Accounts:** name up to 80 characters, may repeat, with soft deletion (`deleted_at`).
- **Payments:** account, amount `decimal(15,2)`, optional payer, period as a date always on day 01. Unique constraint on account and period in the database.
- **Payments have no soft deletion**, unlike v1. With it, the deleted row would keep occupying the account and period pair and prevent recording again. Deleting a payment is permanent.
- **Notes:** account, author user, text up to 1000, required amount `decimal(15,2)`, real date, with soft deletion.
- Payer and author prevent deleting the user in the database.
- The framework doesn't filter soft-deleted records automatically, not even when finding the record from the route. The filter is explicit: a deleted account or note responds 404 in any operation.
- Seeder of the 13 v1 accounts, which creates only those that don't exist by name: Aluguel, Celesc, Internet Casa, Unimed, Uniodonto Conan, Cartão Conan, Cartão Emilly, Transporte Conan, Transporte Emilly, Internet Cell Conan, Internet Cell Emilly, Comida / Flash, Outros gastos Emilly. Do not run it if the spec 04 import is used.

### Period

- A single period reader, used by accounts, payments, notes, and Dashboard. It accepts `YYYY-MM`, `YYYY-MM-DD`, and `DD-MM-YYYY`, and normalizes to day 01. `01-02-2026` is February. The screens use only `YYYY-MM`.
- A page without a period opens the previous month in `America/Sao_Paulo`, never before 09/2025. The same calculation serves the Dashboard.
- A page with an invalid period responds 422. The framework's default parameter reading responds 400, so the conversion needs handling.
- A payment with a missing, empty, or invalid period gives a validation error and saves nothing.
- The 09/2025 limit is a screen rule, as in v1. The server doesn't refuse earlier months, so imported data isn't hidden.

### Status, order, and totals

- Status is calculated, never stored: `unpaid` without a payment, `paid` with an amount greater than zero, `paid_zero` with a zero amount. Labels: Unpaid, Paid, No charge.
- Order: without payment first, then with payment (paid and no charge together). Within each group, by name and then by id.
- The month's total adds up all payments, including those of deleted accounts.
- Total per person: largest to smallest, without the payments that have no payer. The percentage is over the sum of the payments with a payer.
- Counts: `paid` and `paid_zero` count accounts with a payment, including deleted ones. `unpaid` is the number of active accounts minus both, with a minimum of zero. The distortion with deleted accounts is known and **kept by decision**.
- Notes never enter totals or counts.

### Operations

- Accounts page: receives the period and delivers the month's accounts with status and payment, summary, the month's notes, users, and the minimum month.
- Account: create, rename, delete. There is no page for a single account, which eliminates the wrong status v1 returned when viewing or renaming.
- Payment, as a sub-resource of the account: create, edit, delete. Another account's payment responds 404.
- Note: create, edit, delete.
- Every operation returns to the screen on the same month, with a success notice.

### Validation

- Amount: required, a number, from zero up to 999,999,999,999.99, at most two decimal places. The ceiling follows the 14 digits of the screen's field.
- Payer: required if the amount is not zero; optional if it is zero. If sent, it must exist. A zero amount with a payer is accepted and the payer is saved.
- Editing a payment receives all fields. Moving to a month occupied by the same account gives an error on the period; keeping its own month is not a conflict.
- Duplicates are prevented by the database constraint. The violation becomes a validation error on the period, including with two simultaneous requests. Message: `The period has already been taken.`
- Note: all fields are required on creation. On editing, a missing field keeps the current value.
- A note doesn't accept a deleted account on creation or when switching accounts. Editing other fields of a note whose account was already deleted remains allowed, even if the form resends the current account.

### Accounts screen

- Previous and next month buttons. Previous is disabled at 09/2025. No limit for the future.
- Table: account, status, amount, payer, period, actions. An unpaid account offers Pay; the others, Edit and delete payment. Every account offers rename and delete.
- Money field: digits only, the last two are cents. `150050` becomes `R$ 1.500,50`. Up to 14 digits.
- **An empty field is different from zero.** Empty blocks submission. Typing zero records "no charge", disables the payer, and sends it as null.
- Pay: the initial month is the one on screen, the initial payer is the first in the list. Years from 2025 to the greater of the current year and the screen's year, so the displayed month can always be chosen. In 2025, only from September onward.
- Notes: the date starts as today. Deleting a note doesn't ask for confirmation, as in v1. A note saved with a date in another month doesn't appear in the current list.
- A note of a deleted account shows "Deleted account" in place of the name.

### Dashboard

- Donut chart with paid, unpaid, and no charge, and the sum of the three in the center. Previous month, without a selector. Clicking goes to Accounts payable.
- Empty state when the sum is zero.
- The slices have a legend with name and number, so it doesn't depend on color alone.

## Testing Decisions

- A good test sends the request the screen would send and checks the response, page data, and database. Calculations are checked by what the page receives, not by calling the calculation function.
- **Agreed seam:** HTTP feature tests against the full application, with real PostgreSQL isolated per test. The same as spec 01.
- The clock is controlled by the framework's time feature.
- Precedent: spec 01's HTTP tests and factories next to the models.
- Required cases:
  - **Period:** three formats lead to February; missing opens the previous month; month turnover between 9 p.m. and midnight in Brasília; January goes back to December; invalid gives 422 on the page and a field error on the payment.
  - **Payment:** day 15 becomes day 01; a duplicate is refused; the database constraint becomes a validation error and not a 500; positive without a payer is refused; zero without a payer becomes `paid_zero`; empty, negative, three decimal places, above the ceiling, and unknown payer are refused.
  - **Editing:** the same month works, an occupied month is refused, another account's payment gives 404.
  - **Payment deletion:** the account goes back to `unpaid` and accepts a new payment in the same month.
  - **Listing:** exact order, total, and sum per person, without mixing months.
  - **Deleted account:** disappears from the list, its amount stays in the total and in `paid`; renaming, paying, or deleting it again gives 404.
  - **Counts:** without deleted accounts, the sum of the three equals the number of accounts; `unpaid` is never negative.
  - **Notes:** only the requested month, newest first; partial editing changes only the field sent; the total doesn't change; a deleted account is refused on creation and tolerated when editing another field.
  - **Access:** all operations require login.
- Manual check: money field, empty amount versus zero, dialogs, chart in both themes.

## Out of Scope

- Due dates, reminders, fixed-amount recurrence, attachments, and installments.
- Fixing the count distorted by deleted accounts (decided to keep).
- Restoring a deleted account or note from the screen.
- Multi-month reports, search, pagination, and export.
- Using the logged-in user as the note's author (decided to keep the choice).

## Further Notes

- Source: v1 functional mapping, sections 4, 7, 9.3, 9.4, and 11 (items 5, 6, 7, 8, 15, 16, and 19).
- Decisions made in this spec, outside the mapping: permanent payment deletion, amount ceiling, form years following the screen, "Deleted account" text, and tolerance when editing a note of a deleted account.
