# 0011 — Narrower profiles until the rooms exist

- Status: accepted
- Date: 2026-12-07

## Context

Kernel 0.12 refuses a module whose profiles carry conditions or minus rights. The rooms per
department that replace the conditions need further kernel features (assignments as objects) and
the module's own code. The module has to load on kernel 0.12 before those are there.

## Decision

1. All conditions go now. A profile that reached data only through a condition loses that reach
   until its room exists: `department-head` reads only the departments, `member` (which replaces
   `self`) reads only the fee classes.
2. No profile is widened to make up for it: nothing that was reachable only under a condition
   becomes reachable for every holder.
3. User profiles no longer place or remove objects.

## Consequences

- Department heads and members see less until the rooms per department and the module's own data
  operation arrive ([0005](0005-departments-as-rooms.md), [0007](0007-own-data-through-an-operation.md)).
- A tenant administrator must not assign `department-head` at the room `members` by hand to make
  up for it; the tenant administration guide says so.
