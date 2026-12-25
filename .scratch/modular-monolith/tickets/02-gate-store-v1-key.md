# 02: Store the v1 key and clean the real environment

> **Difficulty:** Light: **suggested model:** Haiku (Claude Code) / claude-4.5-haiku-thinking (Cursor). Suggestion only, use whatever model you have to hand.

> **Gate:** human: confirm the v1 key is stored safely, then remove the v1 variables from the real environment

**Spec:** `../SPEC.md`

**What to build:** The real environment no longer holds v1 settings, and the card passwords in the v1 backup can still be read if ever needed.

**Seams:** None

**Blocked by:** `01-remove-v1-import`

Status: dismissed by the operator on 2026-12-25: the v1 backup is no longer needed, so its key does not have to be kept

- [ ] The v1 `APP_KEY` is stored outside the project, and the stored copy was checked before anything was removed
- [ ] `APP_KEY_V1` and `V1_DATABASE_URL` are gone from the real environment
- [ ] The application starts, and a card's balance can be looked up
- [ ] The key's item is removed from the pending-work list
