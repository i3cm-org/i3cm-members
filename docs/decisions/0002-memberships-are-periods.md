# 0002 — Memberships are periods, not a status of the member

- Status: accepted
- Date: 2026-11-27

## Context

Fees are charged per year and per fee class. A member may leave and rejoin, or change fee class at the
turn of a year. A status flag on the member ("active") only knows today, not who was a member in a
past year and in which fee class.

## Decision

1. A membership is an object of its own with entry date, optional exit date and fee class.
2. A member may have several memberships over time.
3. A membership is active in a year when its period overlaps that year.

## Alternatives considered

- **Status and fee class on the member:** loses history; billing for a past year could not be
  repeated or checked.

## Consequences

- Billing and reports can ask "who was a member in year X, in which fee class" with a plain filter.
- A change of fee class is recorded by ending one membership and starting another.
