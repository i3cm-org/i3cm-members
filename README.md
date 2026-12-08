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

The module requires kernel 0.12 and only the module `base`. This version needs a kernel 0.12 with assignments as objects, placement rules, `assign` on
profiles and rights without a room in profiles; kernel 0.12 candidates without them refuse the
module. This repository holds the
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
  answers `{added, removed, withoutAccount, unreadable}`; only the registrar may call it. In the normal case the
  hooks keep the groups current.
- Only the module links a department's room; anyone else, administrators included, gets
  `placement.end_reserved` (409). Nobody assigns `members:department-head` or `members:member` by
  hand: both are marked `assign: "data"`, and the generic page for profiles the kernel plans is not to
  offer them.

## Pages, icons and colour

The views stay the place to work with the data. Beside them the module declares two pages, each
for one level of the kernel's frame; both only read, and the server checks every request they make:

| Page | Level | Shown to | Content |
|---|---|---|---|
| `main` ("My membership") | work | holders of `members:member` | the caller's own data from `myMembership` |
| `setup` ("Fee classes and departments") | module administration | holders of `members:registrar` | the fee classes and the departments with their heads, each a link to the object |

The server of a kernel later than 0.12.0 lists the pages a caller may see (`GET /v1/ui/pages`); its
frame does not read that list yet and opens only a module's page `main`; `setup` becomes reachable
once it opens named pages.

The kernel plans generic pages per module (`profiles`, `module`); they are not in the kernel yet.
Its page for profiles is to offer only the profiles assigned to persons: `registrar`, `reader` and
`board`.

Each view names an icon per type it shows (`icons`), also for `base:Person`; the files are in
`i3cm/ui/icons/`, drawn in `currentColor` only, so they follow the colour scheme. A type carries
only its icon weight: 50 for the module's own types, 10 for `members:Member`, which stands behind
the icon of the person. The module's first colour on the scheme's circle is 3 (`color.start`).
Pages, icons on views, icon weights on types and the colour start need a kernel later than 0.12.0:
kernel 0.12.0 has no pages (`pages`, `GET /v1/ui/pages`), its type check refuses `icons` and
`@iconWeight`, and its packer does not take `i3cm/ui/icons/` into the package. This state is
therefore checked and packed only against a kernel that has them.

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
- `i3cm/ui/icons/` — icons of the views and types (SVG)
- `ops/` — module code: `logic/` (testable without the kernel), `component/` (WebAssembly component), `wit/`
- `docs/` — reference documentation

## License

Apache License 2.0, see [LICENSE](LICENSE).
