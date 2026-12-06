# 0003 — Department membership is a direct reference

- Status: accepted
- Date: 2026-11-27

## Context

Members belong to departments, possibly to several. A department head should see the members of
their departments. On kernel 0.11 that right is a condition along a path of references, and the
length of such paths is limited.

## Decision

1. `Member.departments` references the departments directly (many to many), without an object in
   between.
2. Department membership has no period of its own; history of membership stays with the
   memberships (see [0002](0002-memberships-are-periods.md)).

## Alternatives considered

- **A department membership object with dates:** costs one more step in every rights path and adds
  little beyond what memberships already record.

## Consequences

- The rights path of a department head stays short (on kernel 0.11; on kernel 0.12 rights come from
  rooms, see [0005](0005-departments-as-rooms.md)).
- When a member left a department is not recorded.
