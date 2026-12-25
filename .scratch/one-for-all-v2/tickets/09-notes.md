# 09: Notes of the month

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-accounts-payable.md` (overview: `../SPEC.md`)

**What to build:** The operator records one-off expenses linked to an account, with a chosen author, sees the month's, and can edit or delete them.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `08-rename-and-delete-account`

Status: ready-for-human

- [x] Lists only the notes of the screen's month, newest to oldest, with stable order on equal dates
- [x] Creating requires account, author, text of up to 1000 characters, amount under the money rules, and a valid date
- [x] The date starts as today in the Brasília time zone; the author is chosen in the form
- [x] Editing changes only the fields sent
- [x] Deleting is a soft deletion and doesn't ask for confirmation; editing or deleting an already deleted note gives 404
- [x] Creating a note on a deleted account, or moving a note to one, is refused
- [x] Editing another field of a note whose account was deleted works, even when resending the current account
- [x] A note of a deleted account stays in the list, with the text Deleted account
- [x] Notes don't change the total or the sum per person
