# 0009 — The module acts through its own account

- Status: proposed
- Date: 2026-12-05
- Note (2026-12-07): point 2 is already on `main`; see
  [0011](0011-narrower-profiles-until-rooms-exist.md).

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
