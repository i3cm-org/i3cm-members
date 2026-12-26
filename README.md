# i3cm-members

Due to limitations in my Claude plan, this repo contains only spec and decisions, implementation will be delivered soon.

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

The members module of i3cm, namespace `members:`. It manages the members of an association: a
member is a person with memberships (entry, exit, fee class), may belong to several departments,
and departments have heads. The board has its own documents in a room of its own. Access follows
the domain: the board reads and writes the board documents, a department head reads the members of
the departments they lead, and a member reads their own data through an operation of the module.

The module requires kernel 0.13.0-beta.1 or later and only the module `base`; it uses assignments as
objects, placement rules, `assign` on profiles, rights without a room, pages, default views and
icons, which that kernel has. This repository holds the
declarative part (types, views, texts) and the code (`ops/`, a WebAssembly component).

## Rights through rooms

Rights act at rooms and every room below. The module keeps a room for each department below its
room `members/departments` and creates it itself. A member lies in the rooms of their
departments, and in the room `members` if it was created there; a member who leaves their last
department and would lie in no room is put into `members`. A department head's rights act only at
the rooms of their departments.

- **Departments with room and heads.** When the registrar creates a department, the module creates
  its room, a group `members:department:<id of the department>` in it, and assigns that group the
  profile `members:department-head` at the room. The heads of the department (`heads`) are the
  members of the group: linking or unlinking a head changes the group in the same order. A head
  reads the department, its members and their persons, and nothing else: no memberships, no fee
  classes, no other department. Deleting a department deletes its group and its room.
- **The members' group.** The module keeps a group `members:members` in the room `members` with
  the profile `members:member`: every person who carries the part `members:Member` and has an
  account is in it. A member reads the fee classes; `member` takes the place of the profile `self`
  of earlier versions.
- **Own data.** `POST /v1/modules/members/ops/myMembership` answers the caller's own name, member
  number, salutation, departments and memberships with fee class and annual fee. It reads only the
  caller's own person and writes nothing; a caller who is no member gets `members.not_a_member`
  (404).
- **Persons without an account** cannot be members of a group. The module passes over them and
  names them in its answer (`withoutAccount`); when the person gets an account, the module puts it
  into its groups.
- **Repair.** `POST /v1/modules/members/ops/syncAccounts` rebuilds every group of the module and
  answers `{added, removed, withoutAccount, unreadable}`; only the registrar may call it, as a
  person (`humanOnly`): an agent gets `operation.human_only` (409). In the normal case the hooks
  keep the groups current.
- Only the module links a department's room; anyone else, administrators included, gets
  `placement.end_reserved` (409). Nobody assigns `members:department-head` or `members:member` by
  hand: both are marked `assign: "data"`, and the generic page for profiles the kernel plans is not to
  offer them.

## Agents

An agent a person invited gets a copy of that person's rights, but never profiles meant for people
(`assign: "person"`), such as `members:registrar`. Such an agent therefore normally cannot write
departments, heads or members: it gets `object.not_found` for objects it does not read either
(`room.unknown` when it creates one), and `rights.denied` for those it reads. Only where a tenant administrator assigned
such a profile to it by hand does its order reach the module's hooks; the kernel makes no
assignment, group membership or token in an order of an agent a person invited, so an order that
would make the module change a group (a new department, a changed head, a person with an account
becoming a member) fails as a whole with `grant.reserved`. Agents no person invited, with
assignments a tenant administrator made, are not affected. `syncAccounts` runs only for a person
(`operation.human_only` otherwise). `myMembership` answers for the caller's own identity: an
agent's account is no member and gets `members.not_a_member`.

## Pages, icons and colour

The views stay the place to work with the data. Beside them the module declares two pages, each
for one level of the kernel's frame; both only read, and the server checks every request they make:

| Page | Level | Shown to | Content |
|---|---|---|---|
| `my-membership` ("My membership") | own settings | holders of `members:member` | the caller's own data from `myMembership` |
| `setup` ("Fee classes and departments") | module administration | holders of `members:registrar` | the fee classes and the departments with their heads, each a link to the object |

The module needs kernel 0.13.0-beta.1 or later (`minKernel`). The server lists the pages a caller may see
(`GET /v1/ui/pages`), and the kernel's frame places them by level: `my-membership` in the person
menu (the kernel plans a tab of "My settings" for it), `setup` under **Administration** in the tree. The
server lists both pages for tenant administrators too. Seeing one's own membership is no activity,
so it is a page of one's own settings, not a work page; the module has no work page until the
kernel's short form for a work view comes
([decision 0015](docs/decisions/0015-my-membership-is-a-settings-page.md)).

The kernel plans generic pages per module (`profiles`, `module`); its frame does not list them yet.
Its page for profiles is to offer only the profiles assigned to persons: `registrar`, `reader` and
`board`.

Each type has a default view with its icon (`@defaultView`), so it shows with that icon in search
hits and mixed lists, and links to the view whose entry it is. Each view also names an icon per
type it shows (`icons`), including `base:Person`; inside the view it replaces the type's own one.
The files are in `i3cm/ui/icons/`, drawn in `currentColor` only, so they follow the colour scheme;
the packer carries them in the package. A view's node has no icon of its own in the kernel. The
icon weight orders an object's icons, highest first: 50 for the module's own types, 10 for
`members:Member`, which stands behind the icons of the person (600) and its account (300). The
module's first colour on the scheme's circle is 3 (`color.start`). The templates mark no
classes for states: the colour scheme names none yet.

## Personal data

The module's attributes with personal data are `salutation` and `memberNumber` on `members:Member`;
names and birth date belong to `base:Person`. `memberNumber` is unique, so when a person's data are
blanked, each member needs a replacement value of its own. How data are blanked follows the kernel.

## Uploads

The board's documents are uploaded through a pickup ticket of the kernel and attached to the
document with the rights on it; the module's code does not touch uploads.

## Upgrading from earlier versions

The upgrade runs in one go per tenant, within the kernel's 10-second deadline for module code: it
creates the members' group with its assignment, and for every department its room, group,
assignment and the memberships of its heads; then the kernel places the members into the rooms of
their departments. A second run changes nothing. Then, by hand:

1. Check that `members:registrar`, `members:reader` and `members:board` are assigned as before; the
   kernel carries their assignments over.
2. Remove any assignment of `members:department-head` or `members:member` made by hand; the module
   assigns both itself.
3. Give an account to every head and member who should use the system, and call `syncAccounts` if
   accounts were created while the module was not active.

See [setting up a tenant](docs/tenant-admin/README.md#moving-a-tenant-to-kernel-012-and-members-030).

**Changes in 0.3.1.** The module needs kernel 0.12.8 or later, and its code is built against the
kernel's interface of that version. The registrar may call `syncAccounts` again (0.3.0 refused them
with `members.not_allowed`, because they read no room). Several departments, or a department
together with its heads, can be created in one order (0.3.0 failed with `order.duplicate_ref`). No
data changes: the `upgrade` hook finds everything in place and writes nothing.

**Changes in 0.3.2.** `syncAccounts` refuses parameters with `members.no_parameters` (400), as
`myMembership` does; 0.3.1 ignored them. Both accept only an empty body, `null` or an empty
object and refuse anything else, also a string, a number or an array (`myMembership` refused
only a non-empty object before). The CI checks that `ops/wit/module.wit` is the interface file
of the kernel named by `minKernel`. No data changes: the `upgrade` hook finds everything in
place and writes nothing.

**Changes in 0.4.0.** The page "My membership" is a page of one's own settings (level `self`)
named `my-membership`; it was the work page `main`. The frame shows it in the person menu instead
of the header. Links to `#p=members` or `#p=members/main` show "This page is not available."; the
new address is `#p=members/my-membership`. No data and no rights change: the `upgrade` hook finds
everything in place and writes nothing.

**Changes in 0.4.1.** Member numbers, the names of fee classes and departments, and the titles of
board documents are in the full-text search. The kernel rebuilds the index of the module's types in
the background after the upgrade; everyone finds only what they may read. No data and no rights
change.

**Changes in 0.5.0.** The module needs kernel 0.13.0 or later and is built and checked against it. It behaves
as before; no data and no rights change. Creating departments creates rooms and
so does not work within an explicit transaction (`tx.unsupported`).

**Changes in 0.5.1.** The account of a member or a head can be taken away from the person: the module ends the
memberships in its own groups with it. Until now the kernel refused this (`integrity.violated`,
`reference.type_lost`) while the person was in a group of the module. Memberships in other groups and assignments given to the
person directly still have to end first. No data and no rights change.

**Changes in 0.6.0.** The module needs kernel 0.13.0-beta.1 or later, which refuses to delete an object that others
refer to and can clone objects. Deleting a department still takes it out of its members, and deleting a person out of
their departments. A person with a membership, the head of a department and a fee class in use are not deleted any
more (`object.referenced`); before, the links ended silently. The registrar still takes the
member part off a person but does not delete the person (`rights.denied`). Within an explicit transaction a
member with an account can no longer be created, nor an account given to a member (`tx.unsupported`): the
module puts the person into its groups, and the kernel takes no group memberships there; use an order. A membership is not cloned; a clone of a person is not a member, a clone of a
department needs a name of its own and gets its own room. A person or department that was cloned is deleted only after
`clonedFrom` was unlinked at the clone, or together with the clone. No data and no rights change. Decision:
[0016](docs/decisions/0016-deleting-and-cloning.md).

## Documentation

The reference documentation is in [docs/](docs/README.md):

- [Architecture](docs/architecture.md) and [decisions](docs/decisions/README.md)
- [Types and filters](docs/developer/types.md), [operations, hooks and errors](docs/developer/operations.md),
  [views](docs/developer/views.md), [interfaces](docs/developer/interfaces.md)
- [Operating the module](docs/operator/README.md): build, package, installation, upgrades
- [Setting up a tenant](docs/tenant-admin/README.md): activation, profiles, first steps

## Layout

- `i3cm/module.ts` — module manifest
- `i3cm/types/` — types
- `i3cm/aspects/` — aspects
- `i3cm/i18n/{de,en}.ftl` — texts
- `i3cm/ui/<namespace>.html` — UI templates and the templates of the pages
- `i3cm/ui/<namespace>.ts` — browser code of the pages
- `i3cm/ui/icons/` — icons of the types (SVG)
- `ops/` — module code: `logic/` (testable without the kernel), `component/` (WebAssembly component), `wit/`
- `docs/` — reference documentation

## License

Apache License 2.0, see [LICENSE](LICENSE).
