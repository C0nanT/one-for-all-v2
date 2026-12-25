# Spec: One-for-All v2

Status: ready-for-agent

Single spec for the rewrite. The detail lives in four specs, which **are part of this one** and must be read together with it:

- `specs/01-foundation-and-access.md`: tickets 01 to 03
- `specs/02-accounts-payable.md`: tickets 04 to 10
- `specs/03-transport-card.md`: tickets 11 to 14
- `specs/04-v1-import.md`: tickets 15 to 18

Whoever implements a ticket reads the spec it names. Whoever reviews the whole checks all four.

## Problem Statement

One-for-All v1, in Laravel PHP and Vue, works, but it has open registration, sessions that never expire, defects in payments, notes, and card balances, and two applications for a single operator.

## Solution

A monolith in Laravel for Rust, with Inertia and React screens, that keeps the v1 rules, fixes the known defects, and receives the existing history.

## User Stories

See the User Stories section of each detailed spec.

## Implementation Decisions

- Each module's decisions are in its spec. The cross-cutting rules (money, dates, validation, errors, language) are in spec 01 and apply to all of them.
- The order is given by the tickets' "Blocked by" field. After ticket 03, accounts (04 to 10) and cards (11 to 14) can move in parallel.

## Testing Decisions

- A good test checks only the behavior seen from outside. Agreed seams:
  - HTTP feature tests against the full application, with real PostgreSQL isolated per test;
  - Tacom simulated by the framework's fake HTTP client;
  - direct execution of the import command.
- The tests use a database, so they are shared-state tests.

## Out of Scope

See the Out of Scope section of each detailed spec.

## Further Notes

- Tickets 14 and 17 are human gates. Ticket 17 writes the real v1 data.
