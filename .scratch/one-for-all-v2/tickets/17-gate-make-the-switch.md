# 17: Make the switch from v1 to v2

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

> **Gate:** human: import the real data, compare with v1, and change the passwords

**Spec:** `../specs/04-v1-import.md` (overview: `../SPEC.md`)

**What to build:** The real data moves to v2 and the operator starts using it. The copy of v1 is already in the `one_for_all_v1` database of the shared PostgreSQL, restored from the 2026-12-25 backup.

**Seams:** None

**Blocked by:** `16-import-cards`, `10-dashboard`

Status: ready-for-agent

- [ ] If there were entries in v1 after 2026-12-25, a new backup was made, checked, and restored into `one_for_all_v1`
- [ ] The v1 `APP_KEY` is stored outside the project
- [ ] The v2 database has the migrations and is empty, without seeders and without test data
- [ ] The simulation passed without errors, and the import was run
- [ ] Three months were compared with v1: total, sum per person, and notes
- [ ] Each card's balance was looked up successfully
- [ ] The passwords of the two users that came from the v1 seeder were changed
- [ ] `V1_DATABASE_URL` and `APP_KEY_V1` were removed from the environment
