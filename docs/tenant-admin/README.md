# Setting up the members module in a tenant

## Activation

```sh
curl -X POST -H "Authorization: Bearer $TOKEN" $SERVER/v1/modules/members/activate
```

This version needs kernel 0.13.0-beta.1 or later; an older kernel refuses to install it.

Activating needs the right to grant rights at the root room. It creates the rooms `members`,
`members/departments` and `members-board`, the module's profiles, its account `system` with the
profile `members:keeper` and its account `lookup` with the profile `members:lookup`, and runs the module's `upgrade` hook, which creates the group
`members:members` and, for existing departments, their rooms and groups.

## Profiles

Give the profiles marked "person" to groups (or accounts). The module assigns the profiles marked
"data" itself; do not assign them by hand. Suggested groups are in the last column.

| Profile | Assigned to | Rights | For |
|---|---|---|---|
| `members:registrar` | person | reads, writes, creates and deletes members, memberships, fee classes and departments in `members`; reads, writes and creates persons there, but does not delete persons (only their member part); reads persons in the root room, so that accounts there can become department heads | membership office |
| `members:reader` | person | reads members, memberships, fee classes, departments and persons in `members` | e.g. the treasurer |
| `members:board` | person | reads, writes, creates and deletes board documents in `members-board` | the board |
| `members:department-head` | data | reads the department, its members and their persons, at the room of the department | assigned by the module to the group of each department |
| `members:member` | data | reads the fee classes, at the room `members` | assigned by the module to the group `members:members` |
| `members:keeper` | account | reads the module's data, persons and accounts (persons and accounts also in the root room); creates and closes rooms and groups, grants, places and removes | the module's account `system` only |
| `members:lookup` | account | reads the module's data in `members` and persons in the root room; grants nothing | the module's account `lookup` only, for `myMembership` |

### Department heads

Each department has a room below `members/departments` and a group
`members:department:<id of the department>` in it, with the profile `members:department-head` at that
room. The module creates them with the department and keeps the department's heads in the group:
to make someone a head, the registrar links the person to the department's `heads`; to end it, the
registrar unlinks them. The group changes in the same order. Deleting the department deletes its
group and room.

A head reads the department, its members and their persons, not memberships, fee classes, board
documents or other departments. Do not assign `members:department-head` by hand, in particular not
at the room `members`: there it would reach every department and every member. The generic page
for profiles the kernel plans is not to offer it.

### Members

The group `members:members` in the room `members` holds every person who carries the part
`members:Member` and has an account; the module keeps it current when a member part or an account
is added or removed. Its profile `members:member` lets members read the fee classes. Members read
their own data through the operation `myMembership`
(`POST $SERVER/v1/modules/members/ops/myMembership`).

### Persons without an account

Only a person with an account can be in a group. Heads and members without one are passed over and
named in the module's answers (`withoutAccount`); once the person gets an account, the module puts
it into its groups. To check all groups at once, the registrar calls

```sh
curl -X POST -H "Authorization: Bearer $TOKEN" $SERVER/v1/modules/members/ops/syncAccounts
```

which answers `{added, removed, withoutAccount, unreadable}`.

### Rooms of departments

Only the module links a department's room. A registrar or tenant administrator who tries to link or
unlink `Department.room`, also when creating a department, gets `placement.end_reserved` (409). A
department's room keeps the department's name at creation; renaming the department does not rename
the room, and two rooms may carry the same name.

The kernel places members into the rooms of their departments by the module's placement rule, as
the module's account, and takes them out again when they leave a department.

Groups, memberships in groups and the assignment of profiles go through the kernel's API; see the
kernel's [tenant administration](https://github.com/i3cm-org/i3cm-base/blob/main/docs/tenant-admin/README.md)
and [profiles and rights](https://github.com/i3cm-org/i3cm-base/blob/main/docs/tenant-admin/profiles-and-rights.md).

### Moving a tenant to kernel 0.12 and members 0.3.0

The kernel does not carry over assignments of profiles that had a condition. For this module:

- Not carried over: `members:department-head` and `members:self`. Nothing to do: the module's
  upgrade assigns `members:department-head` to the group of every department and `members:member`
  to the group of all members.
- Carried over: `members:registrar`, `members:reader` and `members:board`. Check that they are
  assigned as before.
- Remove any assignment of `members:department-head` or `members:member` made by hand.
- Give an account to every head and member who should use the system; the module puts them into
  their groups.

## Pages

Beside the views, the module declares two pages. The server lists each to whoever may see it
(`GET /v1/ui/pages`):

- **My membership** (`my-membership`, own settings): for holders of `members:member`, that is every
  member with an account. It shows the member's own data.
- **Fee classes and departments** (`setup`, module administration): for holders of
  `members:registrar`. It lists the fee classes and the departments with their heads; changes are
  made in the views.

The kernel's frame places the pages by level: "My membership" in the person menu (the kernel plans a
tab of "My settings" for it), "Fee classes and departments" under **Administration** in the tree. The
server lists both pages for tenant administrators too. Up to version 0.3.2 "My membership" was the
work page `main`, a button in the header; links to it (`#p=members`, `#p=members/main`) now show
"This page is not available.". The generic page for profiles the kernel plans, not in its frame yet,
is to offer `members:registrar`, `members:reader` and `members:board`.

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

## First steps

1. Activate the module.
2. Create the groups, for example "Membership office" and "Board", and give them the profiles
   marked "person" above.
3. As the registrar: create the fee classes, then the departments with their heads. The module
   creates each department's room and group.
4. Create the persons of the association in the room `members`, add the part `members:Member` to
   them (with a member number) and create their memberships. A part is attached to the existing
   object, for example in an order:
   `{"op": "attach", "id": "<person id>", "type": "members:Member", "values": {"memberNumber": "M-001"}}`
   (or `POST /v1/objects/<person id>/types/members:Member`).
5. Put members into departments by linking `Member.departments`; the module's placement rule puts
   them into the rooms of their departments.

The board stores its documents in the room `members-board`; the file is attached with an upload
ticket of the kernel (see the kernel's API documentation on uploads).
