# Spec 03: Transport card (Tacom)

Order: depends on spec 01. Independent of spec 02.

## Problem Statement

The operator wants to know the balance of the household's transport cards without logging in to the Tacom site with each account. v1 does this, but it shows an old time after refreshing, returns the previous card's balance when the number is changed, turns the day over at 9 p.m., responds with an internal error when the network fails, and stores personal data it doesn't use, including that of already deleted cards.

## Solution

A screen with one block per card, showing balance, holder, and time of the lookup. The day's balance is reused, and the operator can force a refresh. Each card stores its own credentials, with the password encrypted and never displayed. One card's error doesn't get in the way of the others.

## User Stories

### Cards

1. As an operator, I want to register a card with name, credentials, number, and CPF, to look up its balance.
2. As an operator, I want to add an optional description, to tell similar cards apart.
3. As an operator, I want to see all cards ordered by name, to find the one I'm looking for.
4. As an operator, I want an invitation to register when there are no cards, to know where to start.
5. As an operator, I want to edit a card, to correct its data.
6. As an operator, I want to leave the password blank when editing and keep the current one, so I don't need to retype it.
7. As an operator, I want to change the password when it changes at Tacom, so the lookup works again.
8. As an operator, I want leading zeros in the number and CPF to be preserved, so the lookup finds the card.
9. As an operator, I want to be told when I save a number or CPF with characters that aren't digits, so I don't discover the error only at lookup.
10. As an operator, I want to confirm before deleting a card, so I don't lose it by mistake.
11. As an operator, I want deleting the card to delete its stored balances too, so no personal data is left behind.

### Balance

12. As an operator, I want to see the balance when I open the screen, so I don't click on each card.
13. As an operator, I want the screen to appear before the balances arrive, so I don't wait for Tacom.
14. As an operator, I want each balance to load on its own, so a slow card doesn't hold up the others.
15. As an operator, I want the day's balance to be reused, so the screen opens quickly.
16. As an operator, I want to know when the balance came from the cache, to decide whether to refresh.
17. As an operator, I want to force a refresh, to see the balance after a top-up or a trip.
18. As an operator, I want to see the real time of the last lookup, even if the balance didn't change, to know the refresh worked.
19. As an operator, I want to see the holder's name, to confirm whose card it is.
20. As an operator, I want the day to turn over at midnight in Brasília, so the cache follows my day.
21. As an operator, I want changing the number, CPF, or username to discard today's balance, so I don't see the old card's balance.

### Failures and security

22. As an operator, I want a clear message on the card that failed and a way to try again, so I don't reload the whole screen.
23. As an operator, I want to distinguish a delay from a refusal by Tacom, to know whether to try again or review the data.
24. As an operator, I want to keep seeing the other cards when one fails, so I don't lose the whole screen.
25. As an operator, I want the password to never appear on screen, in a response, or in a log, to protect it.
26. As an operator, I want the password to be unreadable in the database, so a leaked backup doesn't expose it.
27. As a maintainer, I want the failure to record the step and status, to find the cause without exposing personal data.
28. As a maintainer, I want to point the system at another Tacom URL, to test without calling the real one.

## Implementation Decisions

### Data

- **Cards:** name, optional description, Tacom username, encrypted password, number, and CPF. Number and CPF are **text**. Permanent deletion.
- **Balances:** card, day, balance `decimal(10,2)`, number reported by Tacom, last use, holder, and instant of the lookup. One per card per day, with a unique constraint in the database.
- The balance's link to the card is required and cascades on delete.
- **Tacom's full response is not stored.** Only the fields above, because holder and last use also need to come back from the cache.
- The instant of the lookup is a column of its own, written on every lookup, even with an identical response.

### Credentials

- Password encrypted with the framework's feature and the v2 application key.
- The password is decrypted **only at the moment of calling Tacom**, not when loading the card. The framework's automatic encrypted column fails the whole query if one value is unreadable, which would bring down the list because of one card. The model holds the encrypted text, outside serialization.
- This way, a card with an unreadable password appears in the list, fails only on its own balance, and can be fixed by editing.
- Username, number, and CPF are sent to the screen, which needs them for editing. The password, never, not even encrypted.
- No owner: every logged-in user sees and changes all cards.

### Validation

- Create: name up to 80, username up to 255, password up to 255, number up to 50, and CPF up to 14 are required. Description up to 500 is optional.
- Edit: a missing field keeps the current one. Description accepts null. An empty password in the form is omitted from the submission; if it reaches the server empty, it is a validation error.
- Number and CPF accept **digits only**. Do not verify the check digit. Spaces at the ends are trimmed beforehand.
- The password is not trimmed.
- Credentials are not tested on save. Repeated cards are accepted.

### Balance lookup

- Sub-resource of the card with two operations, the only ones in the system that respond with JSON: get the balance, which uses today's if there is one, and refresh, which always calls Tacom. The v1 `refresh=1` parameter is not kept.
- The cards page delivers only the cards. Each block fetches its own balance, in parallel.
- Response: balance as decimal text, time of the lookup, whether it came from the cache, card number, last use, and holder. The last two may be null. Last use is delivered but not displayed.
- "Today" is the date in `America/Sao_Paulo`.
- Saved in a single insert-or-update statement, to support simultaneous lookups.
- Changing the number, CPF, or username deletes today's balance in the same transaction as the edit. Changing only the name, description, or password doesn't.
- A failure saves nothing and doesn't return the previous balance as an alternative.

### Tacom integration

- Its own client, registered as a service, with a base URL configurable through `TACOM_BASE_URL`. Default: `https://api.tacom.srv.br`.
- **Step 1, login:** `POST {base}/authentication/v1/auth2/login`, JSON with `username` and `password`. Uses `access_token`, non-empty text.
- **Step 2, card:** `GET {base}/citsoa-recarga/v1/citsbe/recarga/solicitacaocarga/v2/findCartao/{card_number}/0/{cpf}`, with the token in the `Authorization: Bearer` header. The `0` is fixed and its meaning is unknown.
- Fields read: `saldo` (required, a number or numeric text), `codExternoCartao` (if missing, uses the registered number), `dataUsoCartao`, and `dependenteTitular.dependente.nome` (if missing, null).
- `dataUsoCartao` is passed on as it came, without conversion.
- The Tacom token is not stored. Each lookup logs in again.
- Limit of 15 seconds per call, without automatic retry.

### Errors

- 502: Tacom refused, response without a token or balance, network or DNS failure, unreadable password.
- 504: timed out.
- 404: unknown card. 401: no session.
- The body carries a generic message, without the internal reason: `Unable to fetch transport card balance. Please try again later.` For 504: `The transport card service took too long to respond. Please try again later.`
- Log with card id, step (decrypt, login, or lookup), and status received. **Never** password, token, CPF, card number, or response body.
- Number and CPF are part of the step 2 address, so the HTTP client must hide the URL in logs, traces, and error messages. The framework has its own feature for this.

### Screen

- One block per card: name, description, number, username, balance, holder, last update, and "Cached" badge.
- Actions: refresh, edit, delete with confirmation. Refresh is disabled during the lookup.
- After editing the number, CPF, or username, the block fetches the balance again.
- Time displayed in the Brasília time zone.

## Testing Decisions

- A good test checks what the operator receives, what was left in the database, and which calls Tacom received. It doesn't test the Tacom client in isolation.
- **Agreed seams:**
  - HTTP feature tests against the full application, with real PostgreSQL isolated per test;
  - Tacom simulated by the framework's fake HTTP client. The real Tacom is never called in a test.
- Precedent: spec 01's HTTP tests. The v1 card tests are commented out and are **not** a basis, because they contain real personal data.
- Only made-up data in tests, factories, and seeders.
- Required cases:
  - **Password:** no response contains it; the value in the database is not readable; the fake Tacom receives the original, including with spaces at the ends; editing without a password keeps the previous one.
  - **Registration:** leading zeros preserved all the way to the call; number or CPF with punctuation refused.
  - **Cache:** the second lookup of the day doesn't call Tacom; refresh always does; there are never two balances of the same card on one day; at 10 p.m. in Brasília the day's cache is still valid; after midnight, it isn't.
  - **Time:** refreshing with an identical response changes the instant of the lookup.
  - **Editing:** changing the number, CPF, or username forces a new lookup; changing only the name doesn't.
  - **Deletion:** deletes the card and its balances.
  - **Failures:** login refused, no token, no `saldo`, non-numeric balance, and connection failure give 502; a timeout gives 504; none saves a balance.
  - **Isolation:** with one card whose password is unreadable, the list opens, the others have balances, and editing its password fixes it.
  - **Response:** balance as a number and as text; a missing holder becomes null.
  - **Access:** a lookup without a session gives 401 in JSON; a page without a session goes to login.
- Manual check: one lookup with the real Tacom, through the screen; and inspection of the log after a failure, to confirm there is no CPF, number, or password.

## Out of Scope

- Top-ups, trip statements, and balance history on screen.
- Scheduled lookups and low balance alerts.
- Testing credentials on save.
- Operators other than Tacom.
- Showing the card's last use.
- The v1 variables `TACOM_USERNAME`, `TACOM_PASSWORD`, `TACOM_CARD_NUMBER`, and `TACOM_CPF`.

## Further Notes

- The Tacom contract was gathered from the v1 code, not from official documentation. It may change without notice.
- Source: v1 functional mapping, sections 3.2, 4, 8, 9.5, and 11 (items 3, 10, 11, 12, 13, 14, and 18).
- Decisions made in this spec, outside the mapping: requiring only digits in the number and CPF, the 15-second limit, separating 502 from 504, and hiding the lookup URL in the logs.
