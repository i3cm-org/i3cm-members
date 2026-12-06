# Types and filters

All types live in the namespace `members:`. Source: `i3cm/types/members.ts`.

| Type | Attributes | References (opposite end) |
|---|---|---|
| `members:Member` | `memberNumber` (string, unique, indexed), `salutation?` (string, e.g. "Dear Ms Smith") | `departments` → `Department[]` (`members`) |
| `members:Membership` | `entryDate` (LocalDate, indexed), `exitDate?` (LocalDate, indexed) | `member` → `Member` (`memberships`), `feeClass` → `FeeClass` (`memberships`) |
| `members:FeeClass` | `name` (string, unique, indexed), `annualFee` (Money), `active` (boolean, indexed) | — |
| `members:Department` | `name` (string, unique, indexed) | `heads` → `base:Person[]` (`headOfDepartments`) |
| `members:BoardDocument` | `title` (string, indexed), `meetingDate?` (LocalDate, indexed), `kind` (`minutes`, `resolution`, `other`; indexed) | — |

## Member

`Member` requires `base:Person` (`@requires(Person)`): it is a part of the person object itself. A
person who joins gets this part; there is no second object for the same person. Deleting the member
part leaves the person in place.

- `memberNumber` is unique (`@unique`).
- `salutation` is the salutation for letters.
- `departments` lists the departments the member belongs to; the opposite end is
  `Department.members`.

## Membership

A membership covers a period: `entryDate`, an optional `exitDate`, and the `feeClass` that applies in
it. A member may have several memberships over the years, for example after leaving and rejoining or
when the fee class changes at the turn of a year.

A membership is **active in a year** when its period overlaps that year: entry on or before
31 December of the year, and either no exit or an exit on or after 1 January of the year. This is a
convention for modules that bill by year; the module itself has no filter for it.

## Fee class

A fee class has a unique `name`, an `annualFee` (Money) and an `active` flag. `active` is only a
flag: the filter `@activeFeeClass` selects the classes meant for new memberships, and the module does
not stop anyone from using an inactive class.
Which revenue account a fee is booked to is not part of this module.

## Department

A department has a unique `name`, any number of `heads` (persons, not necessarily members) and its
members through `Department.members`. A member may belong to several departments.

## Board document

A board document has content (`@hasContent`): the file itself. `title`, `meetingDate` and `kind` (`minutes`, `resolution`, `other`) describe it. Board documents
live in the room `members-board`.

## Named filters

| Filter | Type | Condition | Meaning |
|---|---|---|---|
| `@current` | `members:Membership` | `exitDate.empty() or exitDate >= today()` | memberships that have not ended |
| `@activeFeeClass` | `members:FeeClass` | `active = true` | fee classes in use for new memberships |

## Planned for kernel 0.12

**Planned:** `Department` gets a required reference `room` to its own room. Department membership
is intended to become mutual, so that the kernel keeps both ends in step. See
[../architecture.md](../architecture.md#planned-for-kernel-012).
