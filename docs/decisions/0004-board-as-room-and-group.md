# 0004 — The board is a room and a group, not a type

- Status: accepted
- Date: 2026-11-27

## Context

The board needs a place for its documents that only it can read. Who sits on the board changes with
elections and is a matter of the tenant's organisation, not of the data model.

## Decision

1. The module brings the room `members-board` and the profile `members:board`.
2. The tenant creates a group for its board and gives it the profile. Board members are members of
   that group.
3. Board documents (`members:BoardDocument`, with content) live in the room `members-board`.

## Alternatives considered

- **A board type with board members as references:** duplicates what groups already do and would
  need its own rights logic.

## Consequences

- Changing the board is a change of group membership, done by whoever administers groups.
- Board documents are protected by the room alone, without conditions.
