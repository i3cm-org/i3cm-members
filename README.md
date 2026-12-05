# i3cm-members

**i3cm brings agentic work to systems of record.** AI agents are fast, flexible and productive.
Business software has to be traceable, true to its data and reliable. i3cm joins the two. Every
change is a transaction and creates a new version, nothing is overwritten, and every state can
be traced and restored. That makes it safe to let agents work directly on the data a business
depends on. The same base scales from one person's knowledge store to replacing an ERP.

**Agents work the way they already do.** Today's agents are at home with Unix tools and file
systems: `ls`, `cat`, `grep`, `find`, editors and pipes. i3cm meets them there instead of
inventing a protocol of their own. The data appears as a file system, and Unix tools read and
write it, with the same rights and the same versioning as the API. Agents need no adapter and no
training on a new interface, so they work at full speed; our current tests confirm this.

**From notes to an application — if you want one.** Agents like to work in plain Markdown files:
notes, decisions, task lists. In i3cm such a working folder is data from the first line — every
file is an object with a type and a history — and it can stay that way: flexible, changed by
agents and people as the work requires. When a way of working has proven itself, it can be
turned into an application with rights, checks and a user interface, while the files remain the
same objects. An existing wiki is brought in with one tool, and a mere pile of documents is
first turned into such a wiki the way agents already do well.

**Quickstart.** One command starts i3cm on your machine: `podman run --rm -it -v $XDG_RUNTIME_DIR/podman/podman.sock:/run/podman.sock ghcr.io/i3cm-org/i3cm-start:<version> up single`. Details, Docker, macOS and Windows, and the start prompts for agents are in [i3cm-start](https://github.com/i3cm-org/i3cm-start) ([start prompts](https://github.com/i3cm-org/i3cm-start/tree/main/prompts)).

**Under heavy development.** i3cm is young and moves fast. Interfaces, data formats and module
contracts are not stable yet, and by design they will change until 1.0. Pin exact versions and
expect breaking changes.

**Built with agentic software engineering.** Agents write most of the code, tests and
documentation. People set the direction, make the decisions and are responsible for the result.
Agents built on other models than the one that wrote a change review it, and every design
decision is recorded.

**Free as a base, open for business.** We believe that base software like this should be free:
it opens up many possibilities and leaves users in control of their own systems. That is why
i3cm is open source under Apache-2.0. We invite everyone to contribute general-purpose modules
as open source too, and we also want specialised software on top of i3cm to be offered under
commercial licenses. Apache-2.0 allows both, and its explicit patent grant protects everyone who
uses or contributes to i3cm.

**Contributions welcome.** Ideas, questions, bug reports and code are all welcome. Topics where
help is especially wanted are collected in the
[Discussions](https://github.com/i3cm-org/i3cm-base/discussions). The
[documentation](https://github.com/i3cm-org/i3cm-base/tree/main/docs) explains the concepts.

**This repository** is the `members` module of [i3cm](https://github.com/i3cm-org/i3cm-base).
Modules bring the business functions, such as tasks, documents and mail. The kernel provides
objects, versions, rights and the interfaces for people and agents.

## About this module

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
