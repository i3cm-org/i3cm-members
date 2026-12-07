# 0007 — Members read their own data through an operation

- Status: proposed
- Date: 2026-12-05
- Note (2026-12-07): the profile `member` is already on `main`; see
  [0011](0011-narrower-profiles-until-rooms-exist.md).

## Context

On kernel 0.11 the profile `self` lets a member read their own person and memberships with
conditions such as `_id = %me`. Kernel 0.12 has no conditions in profiles.

## Decision

1. The profile `self` is replaced by a profile `member`, given to a group of all members that the
   module keeps up to date.
2. A read-only operation, running as the module's own account, returns the calling member's own
   person, member part and memberships.

## Alternatives considered

- **One room per member:** many rooms for a small gain.

## Consequences

- A member without an account is not in the group and has no self-service.
- Open question: the exact form of the operation's answer.
