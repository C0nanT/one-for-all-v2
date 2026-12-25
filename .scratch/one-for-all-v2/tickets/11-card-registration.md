# 11: Card registration

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/03-transport-card.md` (overview: `../SPEC.md`)

**What to build:** The operator registers, sees, edits, and deletes transport cards. The Tacom password is encrypted and never comes back to the screen.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `03-layout-menu-theme-notices`

Status: ready-for-human

- [x] Creates with the spec's field rules; description is optional; repeated cards are accepted
- [x] Lists by name and shows an invitation when there are no cards
- [x] Number and CPF accept only digits and preserve leading zeros
- [x] The password in the database is not readable and doesn't appear in any response, not even encrypted
- [x] Editing without a password keeps the previous one; an empty password sent to the server is refused; the description can be erased
- [x] The password is not trimmed
- [x] A card with an unreadable password in the database doesn't bring down the list, and editing the password fixes it
- [x] Deleting asks for confirmation and is permanent
- [x] Tests and factories use only made-up data
