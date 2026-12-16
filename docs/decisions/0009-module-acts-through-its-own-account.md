# 0009 — The module acts through its own account

- Status: accepted
- Date: 2026-12-05
- Note (2026-12-07): point 2 is already on `main`; see
  [0011](0011-narrower-profiles-until-rooms-exist.md).
- Note (2026-12-07): built as decided in 0.3.0: the account `system` with the profile `keeper`.
  It also grants groups and group memberships, and places and removes objects of every type in
  `members`, because a person carries types of other modules too.
- Note (2026-12-16): a second account `lookup` only reads, for `myMembership`; see
  [0014](0014-own-data-through-an-account-that-grants-nothing.md).

## Context

On kernel 0.12 placing and removing objects in rooms is reserved for accounts of modules, and the
module has to create rooms and groups and assign profiles.

## Decision

1. The module gets its own account with a profile for its hooks: create rooms, grant assignments,
   place and remove its objects, read what it needs for that.
2. No user profile of the module places, removes or grants.

## Consequences

- Rooms, groups and assignments follow the data without manual work.
- What the module's account may do is visible in its profile and reported at activation.
