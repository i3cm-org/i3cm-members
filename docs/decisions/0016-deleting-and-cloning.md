# 0016 — What may be deleted while it is used, and what a clone takes over

- Status: accepted
- Date: 2026-12-25

## Context

From 0.13.0-beta.1 on the kernel keeps the links of a deleted object and refuses the delete while a live
object still refers to it (`object.referenced`); before, the links ended silently. The same kernel clones
objects.

## Decision

1. Belonging to a department is not a reason to keep it: deleting a department takes it out of its members,
   deleting a person takes them out of their departments, by hook and in the same order.
2. A membership keeps its person and its fee class, and a department keeps its heads: these are deleted only
   after the membership or the department, or after the link was changed.
3. The right to delete the member part does not delete the person: a hook asks for `delete` on `base:Person`.
   The kernel lets anyone delete an object who may delete one of its types, and the registrar maintains
   members, not accounts.
4. A clone of a person is not a member: member number, departments and memberships belong to one person.
5. A clone of a department needs a name of its own and gets its own room and group; it does not take over the
   room.
6. A membership is not cloned: a second one over the same period would charge the fee twice.

7. A clone keeps its source: the kernel links it to the source (`clonedFrom`), and the source is deleted only
   after that link was ended at the clone (`unlink`) or together with the clone. The module does not end the
   link by itself; the refusal names the clone.

## Alternatives considered

- **Refuse to delete a department with members:** the registrar would have to unlink every member first; until
  now a delete was enough.
- **Delete the memberships with the person:** they are the record of past fees.
- **End `clonedFrom` in the delete hook:** the kernel protects the source on purpose; a hook would switch that off
  without anyone noticing.

## Consequences

- The hook of point 3 runs for the person itself. If another module makes persons parts of a whole, deleting the
  whole does not ask it.
- A fee class that was ever used stays; it is set inactive (`active`).
