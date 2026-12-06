# 0001 — A member is a part of the person, not an object of its own

- Status: accepted
- Date: 2026-11-27

## Context

An association's members are people who usually already exist in the tenant: as contacts, as
accounts, as debtors of accounting. A separate member object would duplicate name and address and
would have to be kept in step with the person.

## Decision

1. `members:Member` is a part with `@requires(Person)`. A person who joins gets this part on the
   existing `base:Person` object.
2. The member part holds only what is specific to membership: member number and salutation, and the
   departments.
3. Leaving the association ends the membership; deleting the member part leaves the person.

## Alternatives considered

- **A member object referencing the person:** two objects for one human, and every module that
  needs the person has to follow the reference first.

## Consequences

- Name and address are maintained once, on the person.
- Other modules, for example billing modules, can add their own parts to the same person.
- Rights on members also involve rights on persons: the registrar reads and writes persons in the
  room `members`, but does not delete them.
