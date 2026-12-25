# 03: Move transport card into a module and create the shared area

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../SPEC.md`

**What to build:** Transport card becomes the first module, owning its routes, handlers, models, Tacom client, and Tacom configuration. The shared area starts with what it needs: the user model and today's date in Brasília. This sets the pattern the other modules follow. The operator notices nothing.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test
- Tacom simulated by the framework's fake HTTP client

**Blocked by:** `01-remove-v1-import`

Status: ready-for-human

- [x] Everything specific to transport card on the backend lives in its module, which declares its own routes
- [x] The shared area holds the user model and today's date, and refers to no module
- [x] The month rules stay out of the shared area
- [x] The module refers only to itself, the shared area, and the framework
- [x] Items are private unless the module's root or the tests need them
- [x] Addresses, page data, messages, and Tacom requests are unchanged, and no migration was added
- [x] Existing test assertions are unchanged; only imports may differ
- [x] All CI commands pass (Rust and frontend)
