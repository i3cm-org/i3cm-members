# 0008 — Department heads read members, not memberships or fee classes

- Status: accepted
- Date: 2026-12-05
- Note (2026-12-07): built as decided in 0.3.0.

## Context

On kernel 0.12 a department head's rights apply in the room of their department (see
[0005](0005-departments-as-rooms.md)). Memberships and fee classes live in the room `members` and
would need rights there that reach every member.

## Decision

1. A department head reads the members of their departments and their persons.
2. Memberships and fee classes are not readable for department heads.

## Alternatives considered

- **Placing memberships in the department rooms as well:** more placement rules for data a
  department head does not need for their work.

## Consequences

- Department heads lose a right they have on kernel 0.11.
