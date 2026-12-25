# 14: Check with the real Tacom

> **Difficulty:** Light: **suggested model:** Haiku (Claude Code) / claude-4.5-haiku-thinking (Cursor). Suggestion only, use whatever model you have to hand.

> **Gate:** human: register a real card through the screen, check the balance, cause a failure, and review the log

**Spec:** `../specs/03-transport-card.md` (overview: `../SPEC.md`)

**What to build:** Confirmation that the Tacom contract, gathered from the v1 code, still holds, and that nothing sensitive goes to the log.

**Seams:** None

**Blocked by:** `13-daily-cache-and-refresh`

Status: ready-for-agent

- [x] A real card was registered, and the balance matches the one on the Tacom site or app
- [x] Refreshing changed the time; reopening the screen showed Cached
- [x] With a deliberately wrong password, the error message appeared on the card
- [x] The log of that failure contains no password, token, CPF, or card number
- [ ] The test card was deleted, so the database is empty for the import

> Note (2026-12-25): the check was done with the real cards already imported from v1, at the operator's request. There was no test card, and the database was empty at import.
