# Types and filters

All types live in the namespace `members:`. Source: `i3cm/types/members.ts`.

| Type | Attributes | References (opposite end) |
|---|---|---|
| `members:Member` | `memberNumber` (string, unique, indexed, searchable), `salutation?` (string, e.g. "Dear Ms Smith") | `departments` → `Department[]` (`members`), mutual |
| `members:Membership` | `entryDate` (LocalDate, indexed), `exitDate?` (LocalDate, indexed) | `member` → `Member` (`memberships`), `feeClass` → `FeeClass` (`memberships`) |
| `members:FeeClass` | `name` (string, unique, indexed, searchable), `annualFee` (Money), `active` (boolean, indexed) | — |
| `members:Department` | `name` (string, unique, indexed, searchable) | `heads` → `base:Person[]` (`headOfDepartments`), `room` → `base:Room`, required (`department`, at most one) |
| `members:BoardDocument` | `title` (string, indexed, searchable), `meetingDate?` (LocalDate, indexed), `kind` (`minutes`, `resolution`, `other`; indexed) | — |

## Member

`Member` requires `base:Person` (`@requires(Person)`): it is a part of the person object itself. A
person who joins gets this part; there is no second object for the same person. Deleting the member
part leaves the person in place.

- `memberNumber` is unique (`@unique`).
- `salutation` is the salutation for letters.
- `departments` lists the departments the member belongs to; the opposite end is
  `Department.members`. The reference is mutual (`@mutual`): both ends are data, so linking and
  unlinking need write on the member and on the department, and both get a new version. The
  placement rule `memberInDepartments` puts the person into the room of each department.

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

`room` is the department's own room below `members/departments`. It is required: the module's hook
creates the room and links it in the order that creates the department, and the kernel checks the
end at the end of the order. Only the module's account links or unlinks it; anyone else, the tenant
administrator included, gets `placement.end_reserved` (409). The opposite end `department` holds at
most one department per room.

## Board document

A board document has content (`@hasContent`): the file itself. `title`, `meetingDate` and `kind` (`minutes`, `resolution`, `other`) describe it. Board documents
live in the room `members-board`.

## Icon weights

Each type has a default view (`@defaultView`) with its icon and, where one exists, the view whose
entry it is ([views.md](views.md#icons)); a view may name another icon for a type inside it. A type
carries its icon weight (`@iconWeight`, 0 to 1000), by which the icons of an object with several
types are ordered, the heaviest first. The kernel weighs `base:Person` 600 and
`base:PersonAccount` 300:

| Type | Weight | Why |
|---|---|---|
| `members:Membership`, `members:FeeClass`, `members:Department`, `members:BoardDocument` | 50 | standalone objects |
| `members:Member` | 10 | a part of the person: its icon stands behind those of the person and its account |

## Named filters

| Filter | Type | Condition | Meaning |
|---|---|---|---|
| `@current` | `members:Membership` | `exitDate.empty() or exitDate >= today()` | memberships that have not ended |
| `@activeFeeClass` | `members:FeeClass` | `active = true` | fee classes in use for new memberships |
| `@anyDepartment` | `members:Department` | `name.exists()` | internal to the hook `closeDepartment`: every department matches, so deleting one leaves the filter and runs the hook; not meant for views or queries |
