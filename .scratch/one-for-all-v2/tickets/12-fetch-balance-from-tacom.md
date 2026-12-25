# 12: Fetch balance from Tacom

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/03-transport-card.md` (overview: `../SPEC.md`)

**What to build:** On opening the screen, each card fetches its own balance from Tacom and shows amount, holder, and time. If one fails, it shows the message with an option to try again, and the others carry on as normal. Still without a cache.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test
- Tacom simulated by the framework's fake HTTP client

**Blocked by:** `11-card-registration`

Status: ready-for-human

- [x] The page opens without waiting for Tacom, and the balances are fetched in parallel, one request per card
- [x] The fake Tacom receives username, original password, number, and CPF with leading zeros, in the two calls described in the spec
- [x] A balance as a number or as text is accepted; a missing external number uses the registered one; a missing holder and last use become null
- [x] Login refused, a response without a token, without a balance, or with a non-numeric balance, connection failure, and an unreadable password give 502, with the spec's generic message
- [x] A timeout, with a limit of 15 seconds per call, gives 504 with its own message
- [x] An unknown card gives 404; without a session, the lookup gives 401 in JSON
- [x] The base URL comes from `TACOM_BASE_URL`, with the spec's default
- [x] The failure records card id, step, and status
- [x] Password, token, CPF, and card number don't appear in a log, trace, or error message; the lookup URL is hidden
- [x] With one card whose password is unreadable, the others keep showing balances
