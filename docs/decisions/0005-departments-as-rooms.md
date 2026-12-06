# 0005 — Each department gets a room of its own

- Status: proposed
- Date: 2026-12-05

## Context

Kernel 0.12 takes rights only from rooms: conditions in profiles go away. The right of a department
head to see the members of their departments, today a condition along references, needs another
form.

## Decision

1. Each department gets its own room below the room `members`, referenced by the department.
2. Placement rules put a member into the rooms of their departments.
3. Each department has a group; the module keeps the heads in it, and the group gets the profile
   `members:department-head` at the department's room.
4. The module's hooks create the room and group with the department and close them when it is
   deleted. Rooms are found through the department's reference, never by name.

## Alternatives considered

- **One room per member:** many rooms, and the department head's right would have to be given per
  member.
- **Keeping members only in the room `members`:** a department head could then only be given rights
  on all members.

## Consequences

- Department heads' rights follow department membership without conditions.
- The module needs code (hooks) for the first time.
- Renaming a department does not rename its room. Rooms are found through the department's
  reference, so two rooms with the same name do no harm.
