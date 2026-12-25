# Architecture

## Parts of the module

| Part | Path | Content |
|---|---|---|
| Manifest | `i3cm/module.ts` | name, version, smallest kernel, colour start number, required modules, rooms, profiles, carriers, placement rules, named filters, operations, hooks, pages |
| Types | `i3cm/types/members.ts` | `Member`, `Membership`, `FeeClass`, `Department`, `BoardDocument` |
| Aspects | `i3cm/aspects/members.ts` | the views `departments`, `memberships`, `feeClasses`, `board`, with the icon of each type they show |
| Texts | `i3cm/i18n/{de,en}.ftl` | labels in German and English |
| UI templates | `i3cm/ui/members.html` | snippets for a member and a board document; the templates of the pages `my-membership` and `setup` |
| Browser code | `i3cm/ui/members.ts` | the components of the pages; they only read |
| Icons | `i3cm/ui/icons/` | SVG icons of the types |
| Code | `ops/` | operations and hooks as a WebAssembly component (Rust): `logic/` holds the logic and its tests, `component/` the binding to the kernel |

## Data model

```
base:Person ──(part)── members:Member ──departments (mutual)──▶ members:Department ──heads──▶ base:Person
                               │                                        │
                               │                                        └──room──▶ base:Room (one per department)
                               └──memberships──▶ members:Membership ──feeClass──▶ members:FeeClass

members:BoardDocument (with content), in the room members-board
```

- A **member** is a part of a person, not an object of its own. A person who joins gets the part
  `members:Member` on the existing `base:Person` object ([decision 0001](decisions/0001-member-is-a-part-of-the-person.md)).
- A **membership** is an object with a period: entry date, optional exit date and fee class. A member
  may have several memberships over the years ([decision 0002](decisions/0002-memberships-are-periods.md)).
- A **department** has heads (persons) and members, and a room of its own. Department membership is
  a direct, mutual reference between member and department, without an object in between
  ([decision 0003](decisions/0003-department-membership-as-a-reference.md),
  [decision 0010](decisions/0010-department-membership-is-mutual.md)).
- The **board** is not a type. It is a room (`members-board`) and a group that the tenant creates and
  gives the profile `members:board` ([decision 0004](decisions/0004-board-as-room-and-group.md)).

## Rooms

| Room | Holds |
|---|---|
| `members` | memberships, fee classes, departments, the persons of the association created there, the group `members:members` |
| `members/departments` | the rooms of the departments, nothing else |
| one room per department, below `members/departments` | the department, its members, its group `members:department:<id>` with its memberships, and the assignment of `members:department-head` |
| `members-board` | the board's documents |

A department's room carries the department's name at creation; it does not follow a rename, and two
rooms may carry the same name. The module finds a room through the department's end `room`, never by
name ([decision 0005](decisions/0005-departments-as-rooms.md)).

## Placement rules

| Rule | Places | Into |
|---|---|---|
| `departmentInRoom` | a department | the room at its end `room` |
| `memberInDepartments` | a member (the whole person object) | the room of each of its departments; the room `members` only as a fallback, when a member leaves its last department and would lie in no room |

Unlinking a department takes back exactly that placement. The end `room` is required, so every
department has a target. Only the module's account links or unlinks it, also when the department is
created; anyone else gets `placement.end_reserved` (409).

## Rights

Rights come from the module's profiles and act at the rooms where a profile is assigned and below.
Profiles carry no conditions.

| Profile | Assigned | By |
|---|---|---|
| `registrar`, `reader`, `board` | to people (`assign: "person"`); their rights name the module's rooms | the tenant administrator |
| `department-head` | to the group of each department, at the department's room (`assign: "data"`) | the module |
| `member` | to the group `members:members`, at the room `members` (`assign: "data"`) | the module |
| `keeper` | to the module's account `system` (`assign: "account"`) | the kernel, at activation |
| `lookup` | to the module's account `lookup` (`assign: "account"`) | the kernel, at activation |

- `department-head` and `member` name no room in their rights; they act only at the room of the
  assignment the module makes. `department-head` reads the department, members and persons, not
  memberships or fee classes ([decision 0008](decisions/0008-department-heads-read-members-only.md)).
  `member` reads the fee classes; a member's own data come from the operation `myMembership`
  ([decision 0007](decisions/0007-own-data-through-an-operation.md)).
- `keeper` is the only profile that places, removes or grants
  ([decision 0009](decisions/0009-module-acts-through-its-own-account.md)). It reads the module's
  types, persons and accounts (also in the root room, where heads may live), writes departments
  (for the end `room`), creates and deletes rooms, grants groups, group memberships and
  assignments, and places and removes objects of every type in `members` (a person carries types of
  other modules too). It holds every right of `department-head` and `member` itself, so it may
  assign them. An assignment names its profile by name (`members:department-head`), so the
  module reads no profile objects.
- `lookup` only reads: the module's types in `members` and persons in the root room. The data
  source `myMembership` acts through it, so it never acts through an account that may grant.

## Code

The module's account runs every hook; the hooks bring the structure to a target state and write
only what differs, so a second run writes nothing and their order in one order does not matter.

| Operation | Runs | Does |
|---|---|---|
| `departmentRoom` | after a department is created | creates the room and links it in the same order, the group and its assignment, and puts the heads in |
| `syncHeads` | after a head is linked or unlinked | the department's group holds exactly its heads with an account |
| `closeDepartment` | after a department is deleted (filter `@anyDepartment` on leave, with `old`) | takes the department out of its members, deletes the group (its memberships and assignment end with it), then the room |
| `guardPerson` | before `members:Member` is deleted, as the caller | refuses to delete the whole person without `delete` on `base:Person` |
| `syncMembers` | after `members:Member` is created, attached, detached or deleted | the person is in `members:members` exactly when it is a member with an account; a deleted one is taken out of its departments |
| `syncAccount` | after `base:PersonAccount` is created or deleted | the same for this person, and the groups of the departments it heads |
| `syncAccounts` | called by the registrar, as a person (`humanOnly`) | rebuilds every group; a repair tool |
| `myMembership` | called by a member, through the account `lookup` | the caller's own data, read only |
| `upgrade` | on activation and on every new version | builds all of the above for the existing data, in one go |

Persons the module's account cannot read are not added to a group, and existing memberships whose
member it cannot read are kept; the hooks name both under `unreadable` (person ids and
group-membership ids). A head it cannot read at all is not shown at the end `heads` and is neither
added nor named. The hooks for one person (`syncMembers`, `syncAccount`) read only that
person's own group memberships; `syncAccounts` and `upgrade` read every member, department, head
and group membership once, which bounds them by the kernel's deadline of 10 s for one order.

Groups are found by a fixed name (`members:department:<id>`, `members:members`); group names are
unique in a tenant. After a department is deleted its end `room` is gone, so `closeDepartment` finds
the room as the room its group lies in. If the group is missing, the room is usually left behind
(no user profile reads rooms, so `old` rarely names it); the hook answers `closed: false`,
`room: null`, and the tenant administrator has to find and delete the room. There is no end from a department to its group: the
registrar writes departments and could otherwise point one at a foreign group. Details and errors:
[developer/operations.md](developer/operations.md).

The handlers act as `system`, which grants, and run only as hooks, so they cannot be `humanOnly`;
`typecat check` warns about each (`operation.grants_without_human`). An agent a person invited
holds no profile meant for people unless a tenant administrator assigned it by hand; then the
kernel makes no assignment, group membership or token in its order, and an order that would make
the hooks change a group fails as a whole with `grant.reserved`. `syncAccounts` is `humanOnly`: an
agent cannot start it.

`lookup` reads persons in the root room because a member's person may lie there (an account's
person, for example) and the caller usually has no right on their own person: the kernel's own
profile for a person, `base:self`, acts only in the person's personal room.

## Dependencies

Requires only `base`. `members:Member` is a part of `base:Person`, and department heads are persons.
Group memberships need an account (`base:PersonAccount`) on the person: a person without one is
passed over. The module knows no other module: links from memberships or fee classes to accounting
live in customizing modules that require both (see [developer/interfaces.md](developer/interfaces.md)).

## Planned

- Classes for states, once the colour scheme names them.
- A work view "Members" (a page of the level `work`, named `main`) once the kernel has the short
  form for work views.
- Personal data: how `salutation` and `memberNumber` are blanked follows the kernel; a unique member
  number then needs a replacement value per member.
- No package for kernel 0.11 is made from this state; the state for kernel 0.11 stays at the
  existing tags.
