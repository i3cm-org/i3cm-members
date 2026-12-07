# Architecture

## Parts of the module

| Part | Path | Content |
|---|---|---|
| Manifest | `i3cm/module.ts` | name, required modules, rooms, profiles, named filters |
| Types | `i3cm/types/members.ts` | `Member`, `Membership`, `FeeClass`, `Department`, `BoardDocument` |
| Aspects | `i3cm/aspects/members.ts` | the views `departments`, `memberships`, `feeClasses`, `board` |
| Texts | `i3cm/i18n/{de,en}.ftl` | labels in German and English |
| UI templates | `i3cm/ui/members.html` | snippets for a member and a board document |

There is no `ops/` directory: the module has no operations, hooks or schedules. Everything it does
is declared and carried out by the kernel.

## Data model

```
base:Person ──(part)── members:Member ──departments──▶ members:Department ──heads──▶ base:Person
                               │
                               └──memberships──▶ members:Membership ──feeClass──▶ members:FeeClass

members:BoardDocument (with content), in the room members-board
```

- A **member** is a part of a person, not an object of its own. A person who joins gets the part
  `members:Member` on the existing `base:Person` object ([decision 0001](decisions/0001-member-is-a-part-of-the-person.md)).
- A **membership** is an object with a period: entry date, optional exit date and fee class. A member
  may have several memberships over the years ([decision 0002](decisions/0002-memberships-are-periods.md)).
- A **department** has heads (persons) and members. Department membership is a direct reference
  between member and department, without an object in between ([decision 0003](decisions/0003-department-membership-as-a-reference.md)).
- The **board** is not a type. It is a room (`members-board`) and a group that the tenant creates and
  gives the profile `members:board` ([decision 0004](decisions/0004-board-as-room-and-group.md)).

## Rooms

| Room | Holds |
|---|---|
| `members` | members, memberships, fee classes, departments, and the persons of the association |
| `members-board` | the board's documents |

## Rights

Rights come from the module's profiles; a tenant administrator gives them to groups or accounts.
On kernel 0.12 rights carry no conditions; a profile acts at the rooms where it is assigned
([decision 0011](decisions/0011-narrower-profiles-until-rooms-exist.md)):

- The profile `department-head` grants nothing yet.
- The profile `member` replaces `self` and reads only the fee classes
  ([decision 0007](decisions/0007-own-data-through-an-operation.md)).
- No profile places objects in rooms or removes them; on kernel 0.12 only accounts of modules may
  do that ([decision 0009](decisions/0009-module-acts-through-its-own-account.md)). The module has
  no account of its own yet, so persons of the association are created in the room `members`.

What `department-head` and `member` reached through conditions on kernel 0.11 comes back with the
rooms below. See [tenant-admin/README.md](tenant-admin/README.md) for the profiles.

## Dependencies

Requires only `base`. `members:Member` is a part of `base:Person`, and department heads are persons.
The module knows no other module: links from memberships or fee classes to accounting live in
customizing modules that require both (see [developer/interfaces.md](developer/interfaces.md)).

## Planned for kernel 0.12

Kernel 0.12 takes rights only from rooms. **Planned** (proposals, see decisions 0005 and 0007 to
0010), not yet on `main`:

- Each department gets a room of its own below the room `members`; a department head's rights apply
  in the rooms of their departments instead of at the module's room
  ([decision 0005](decisions/0005-departments-as-rooms.md)).
- Members are placed into the rooms of their departments by placement rules, so the rooms follow
  department membership.
- The module gets code (`ops/`) for the first time: hooks that create and close the room and group
  of a department, keep the heads and members of those groups in step, and an upgrade step for
  existing data.
- The profile `member` is given to a group of all members that the module keeps, and a read-only
  operation returns a member's own data
  ([decision 0007](decisions/0007-own-data-through-an-operation.md)).
- Department heads read members and their persons, no longer memberships or fee classes
  ([decision 0008](decisions/0008-department-heads-read-members-only.md)).
- The module gets its own account, which places, removes and grants
  ([decision 0009](decisions/0009-module-acts-through-its-own-account.md)); department membership
  becomes mutual ([decision 0010](decisions/0010-department-membership-is-mutual.md)).
- The file transfer for board documents changes with the kernel's new upload procedure.
- Personal data: `salutation` and `memberNumber` are the module's personal attributes (names belong
  to `base:Person`). How they are blanked when a person asks for erasure follows the kernel; a unique
  member number then needs a replacement value per member.
- Releases for kernel 0.12 only: after the rebuild no package for kernel 0.11 is made; the state for
  kernel 0.11 stays at the existing tags.

Open questions: how far the upgrade for existing data goes (all at once or in repeatable steps) is
not settled yet.
