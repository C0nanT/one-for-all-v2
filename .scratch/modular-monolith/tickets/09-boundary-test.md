# 09: Enforce the module boundaries and document them

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../SPEC.md`

**What to build:** CI fails when a module depends on another, naming the file and the forbidden dependency. The project instructions explain the modules, so developers and coding agents put new code in the right place.

**Seams:**

- Boundary test that reads the source files and checks dependencies between modules

**Blocked by:** `08-split-transport-card-page`

Status: ready-for-human

- [x] The test covers the Rust modules, the frontend modules, and the pages
- [x] A module referring to another fails, except home using another module's root
- [x] Home reaching deeper than another module's root fails
- [x] The shared area referring to a module fails
- [x] References through absolute paths, relative paths, and grouped imports are all detected
- [x] Each failure names the file and the forbidden dependency
- [x] Sample source text proves that each rule catches a violation and accepts valid code
- [x] A new module is covered without editing the test
- [x] The project instructions describe the layout, the dependency rules, what belongs in the shared area, the rules on foreign keys and tables between modules, and how to add a module
- [x] The project instructions no longer tell readers to organize code by kind
- [x] All CI commands pass (Rust and frontend)
