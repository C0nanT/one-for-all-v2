# 13: Daily cache and refresh

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/03-transport-card.md` (overview: `../SPEC.md`)

**What to build:** The day's balance is reused and marked as Cached. The operator forces a refresh whenever they want and sees the real time of the lookup.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test
- Tacom simulated by the framework's fake HTTP client

**Blocked by:** `12-fetch-balance-from-tacom`

Status: ready-for-human

- [x] The second lookup of the day doesn't call Tacom and returns the same fields, including holder and last use
- [x] Refreshing always calls Tacom and changes the time, even with an identical response
- [x] The day follows `America/Sao_Paulo`: at 10 p.m. the cache is still valid; after midnight, it isn't
- [x] There is at most one balance per card per day, guaranteed in the database and saved in a single statement
- [x] A failure doesn't save a balance or return the previous one
- [x] Changing the number, CPF, or username deletes today's balance, and the screen fetches again; changing the name, description, or password doesn't
- [x] Deleting the card deletes its balances
- [x] Tacom's full response is not stored
- [x] The refresh button is disabled during the lookup, and the time appears in the Brasília time zone
