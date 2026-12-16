# 0011 — Narrower profiles until the rooms exist

- Status: accepted; point 1 superseded by [0005](0005-departments-as-rooms.md) and
  [0007](0007-own-data-through-an-operation.md)
- Date: 2026-12-07
- Note (2026-12-07): with 0.3.0 the interim ends: `department-head` reads its department's members
  at the department's room, and `member` is assigned by the module. Points 2 and 3 still hold.
  The module's own account exists now, but "persons of the association must be created in the
  room `members`" has not ended entirely: the placement rule puts a member into the rooms of their
  departments, and into `members` only as a fallback when the member leaves their last department.
  A person created elsewhere that belongs to no department is not placed into `members`; create
  such persons in `members`, as before.

## Context

Kernel 0.12 refuses a module whose profiles carry conditions or minus rights. The rooms per
department that replace the conditions need further kernel features and the module's own code.
The module has to load on kernel 0.12 before those are there.

## Decision

1. All conditions go now. A profile that reached data only through a condition loses that reach
   until its room exists: `department-head` grants nothing, `member` (which replaces `self`) reads
   only the fee classes.
2. No profile is widened to make up for it: nothing that was reachable only under a condition
   becomes reachable for every holder.
3. User profiles no longer place or remove objects.

## Alternatives considered

- **Keep `department-head` reading all departments:** drop only the condition and let the profile
  read every department and every member in the room `members`. That widens the profile: every
  department head would see every member. Rejected.

## Consequences

- Department heads and members see less until the rooms per department and the module's own data
  operation arrive ([0005](0005-departments-as-rooms.md), [0007](0007-own-data-through-an-operation.md)).
- A tenant administrator must not assign `department-head` at the room `members` by hand to make
  up for it; the tenant administration guide says so.
- When a tenant moves to kernel 0.12, assignments of `department-head` and `self` are not carried
  over.
- Nobody can place an existing person into the room `members` until the module's own account
  exists ([0009](0009-module-acts-through-its-own-account.md)). Persons of the association must be
  created in the room `members` for now.
