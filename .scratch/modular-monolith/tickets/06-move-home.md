# 06: Move home into a module and connect the dashboard

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../SPEC.md`

**What to build:** Login, logout, session expiry, and the dashboard form the home module. The dashboard gets its month and counts from a single operation exposed by accounts payable, and no longer queries accounts or payments itself.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `05-clean-up-accounts-payable`

Status: ready-for-human

- [x] Login, logout, session-expiry handling, and the dashboard live in the home module
- [x] Accounts payable exposes, at its root, one operation returning the default month and its paid, unpaid, and no-charge counts
- [x] Home uses only that operation from accounts payable
- [x] Payments of deleted accounts still count as before, and unpaid never goes below zero
- [x] The Inertia middleware is in the shared area
- [x] The root route file only applies the login protection and joins the modules' routes
- [x] The old folders organized by kind are gone, except application-wide configuration and setup
- [x] Existing test assertions are unchanged; only imports may differ
- [x] All CI commands pass (Rust and frontend)
