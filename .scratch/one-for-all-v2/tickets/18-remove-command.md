# 18: Remove the import command

> **Difficulty:** Light: **suggested model:** Haiku (Claude Code) / claude-4.5-haiku-thinking (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/04-v1-import.md` (overview: `../SPEC.md`)

**What to build:** With the switch complete, the import code leaves the project. The v1 database and backup are not touched.

**Seams:** None

**Blocked by:** `17-gate-make-the-switch`

Status: replaced by `../../modular-monolith/tickets/01-remove-v1-import.md`

- [ ] The command, the second connection, the v1 variables in the example environment, and the import tests and fixtures were removed
- [ ] No dependency used only by the import remains
- [ ] The CI commands pass
