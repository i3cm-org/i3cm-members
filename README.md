# i3cm-members

The members module of i3cm, namespace `members:`. It manages the
members of an association: a member is a person with memberships (entry, exit, fee class), may
belong to several departments, and departments have heads. The board has its own
documents in a room of its own.

Access rules follow the domain: the board reads and writes the board documents, a
department head sees the members of the departments they lead, and a member with the
profile `self` sees their own data.

The module has no code of its own; it is declarative only.

## Dependencies

Requires `base`. `members:Member` is a part of a `base:Person`, and department heads
are persons.

## Rooms

- `members` — members, memberships, fee classes, departments and the persons of the
  association
- `members-board` — the board's documents

## Types

| Type | Attributes | References (opposite end) |
|---|---|---|
| `members:Member` | `memberNumber` (string, unique, indexed), `salutation?` (string, e.g. "Dear Ms Smith") | `departments` → `Department[]` (`members`) |
| `members:Membership` | `entryDate` (LocalDate, indexed), `exitDate?` (LocalDate, indexed) | `member` → `Member` (`memberships`), `feeClass` → `FeeClass` (`memberships`) |
| `members:FeeClass` | `name` (string, unique, indexed), `annualFee` (Money), `active` (boolean, indexed) | — |
| `members:Department` | `name` (string, unique, indexed) | `heads` → `base:Person[]` (`headOfDepartments`) |
| `members:BoardDocument` | `title` (string, indexed), `meetingDate?` (LocalDate, indexed), `kind` (`minutes`, `resolution`, `other`; indexed) | — |

- `Member` requires `base:Person`: a person who joins gets this part on the person
  object itself; there is no second object for the same person.
- A member may have several memberships over the years (rejoining, change of fee
  class at the turn of a year). A membership is active in a year when its period
  overlaps that year.
- `BoardDocument` has content (the document itself).

Named filters:

- `@current` — memberships that have not ended:
  `exitDate.empty() or exitDate >= today()`
- `@activeFeeClass` — fee classes in use for new memberships: `active = true`

## Profiles

- `members:registrar` reads, writes, creates, deletes, places and removes members,
  memberships, fee classes and departments in the room `members`. It reads, writes,
  creates, places and removes persons there, but does not delete them: only the member
  part is deleted. It also reads persons in the root room, so that accounts there can
  be linked as department heads. Only this profile writes department heads and
  department memberships, because the rights of department heads depend on them; it
  is meant for the membership office, not for department heads.
- `members:reader` reads members, memberships, fee classes, departments and persons in
  the room `members`, e.g. for a treasurer.
- `members:department-head` reads, in the room `members`:
  - departments the account heads (`heads = %me`);
  - members and persons of those departments (`departments.heads = %me`);
  - the memberships of those members (`member.departments.heads = %me`);
  - all fee classes.
- `members:board` reads, writes, creates, deletes, places and removes board documents
  in the room `members-board`. It is meant for the tenant's board group.
- `members:self` reads the account's own person and member part (`_id = %me`), its
  own memberships (`member = %me`) and all fee classes.

## Views

| View | Shows |
|---|---|
| `departments` ("Departments") | departments with name and member count; below each its members in a folder, heads in a tab. A member shows last name, first name and member number, with tabs for memberships (entry, exit) and departments. |
| `memberships` ("Current memberships") | memberships matching `@current`, grouped by year of entry, with entry and exit; member and fee class in tabs |
| `feeClasses` ("Fee classes") | fee classes with name, annual fee, active flag and number of memberships |
| `board` ("Board documents") | board documents grouped by year of the meeting, with title, meeting date and kind; the content as a file |

UI snippets (`i3cm/ui/members.html`): a member in `departments` shows the member
number; a board document in `board` shows kind and meeting date. The module has no
buttons.

Texts are available in English and German.

## Layout

- `i3cm/module.ts` — module manifest
- `i3cm/types/` — types
- `i3cm/aspects/` — aspects
- `i3cm/i18n/{de,en}.ftl` — texts
- `i3cm/ui/<namespace>.html` — UI templates

## License

Apache License 2.0, see [LICENSE](LICENSE).
