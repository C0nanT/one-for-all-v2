# 03: Layout, menu, theme, and notices

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/01-foundation-and-access.md` (overview: `../SPEC.md`)

**What to build:** The logged-in operator navigates through a sidebar between Dashboard, Accounts payable, and Transport card, switches the theme, and logs out, on computer and phone. Actions show temporary notices. The modules' pages exist, empty and protected, for specs 02 and 03 to fill in.

**Seams:**

- HTTP feature tests against the full application, with real PostgreSQL isolated per test

**Blocked by:** `02-login-logout-and-protection`

Status: ready-for-agent

- [x] Menu with Dashboard, Accounts payable, Transport card, theme, and log out, with the current page highlighted
- [x] The `/`, `/accounts-payable`, and `/transport-card` pages require login, with a test for each one
- [x] Sidebar collapsible on small screens
- [x] v1 light and dark palettes; components written in React
- [x] Theme saved in `localStorage`, key `theme`; the first visit follows the system; it doesn't flash on load
- [x] Success and error notices use Inertia's flash and disappear on their own
- [x] An action that fails because of an expired session or CSRF token says that the session expired
- [x] Submit buttons are disabled during the action
- [ ] Manual check: theme, phone, and session kept when reopening the browser
