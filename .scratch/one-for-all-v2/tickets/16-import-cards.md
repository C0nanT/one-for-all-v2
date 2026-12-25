# 16: Import cards

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/04-v1-import.md` (overview: `../SPEC.md`)

**What to build:** The command now brings the cards too, with the Tacom password converted from the v1 key to the v2 one, ready to look up balances without retyping.

**Seams:**

- Direct execution of the import command, with real PostgreSQL
- Tacom simulated by the framework's fake HTTP client

**Blocked by:** `15-import-users-accounts-payments-notes`, `13-daily-cache-and-refresh`

Status: ready-for-human

- [x] A value encrypted by Laravel PHP, with a test key, is decrypted correctly
- [x] The old key comes from `APP_KEY_V1` and doesn't enter the framework's list of previous keys
- [x] After importing, the fake Tacom receives the original password
- [x] A password in the PHP serialized format is extracted, including with accents; an ordinary password resembling that format is not changed
- [x] A wrong key or unreadable password interrupts, writes nothing, and lists the ids of all cards with a problem
- [x] A number or CPF with a character that isn't a digit is imported as is, with a warning
- [x] Cards and balances are part of the empty destination check; v1 balances are not carried over
- [x] Cards are part of the simulation, the summary, and the sequence adjustment
- [x] The output contains no password, CPF, or card number
