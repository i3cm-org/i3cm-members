# Operations and hooks

The operations and hooks are code in `ops/` (a WebAssembly component); they are declared in
`i3cm/module.ts`. Operations are called with `POST /v1/modules/members/ops/<name>` and the caller's
rights. Hooks run only as hooks (`hookOnly`); called any other way, the kernel refuses them with
`module.hook_only`.

Every hook acts as the module's account `system` (profile `keeper`) and brings rooms, groups,
group memberships and assignments to a target state. It writes only what differs, in one call of
the order, so a second run writes nothing and the order in which the hooks of one order run does
not matter. What a hook writes belongs to the order that triggered it: if the hook fails, the whole
order is refused. The local names a hook gives the objects it creates are made from what
identifies them (the department's id for its room, the group's name, group and person for a
membership, group and profile for an assignment), because the kernel keeps one set of local names
for an order and the orders of its hooks. So one order may create several departments, or create a
department and link its heads. One limit remains: an object created, deleted and created again in
one order gets the same name twice (for example a head linked, unlinked and linked again), and the
kernel refuses that order with `order.duplicate_ref`; make such changes in separate orders. The
limit goes once the kernel keeps local names per call of `order`.

## What the module keeps

| Object | Name | Lies in | Found by |
|---|---|---|---|
| room of a department | the department's name at creation | `members/departments` | the department's end `room` |
| group of a department | `members:department:<id of the department>` | the department's room | its name |
| assignment of `members:department-head` | — | the department's room | the group's end `assignments`, `profileRooms` false |
| group of all members | `members:members` | `members` | its name |
| assignment of `members:member` | — | `members` | the group's end `assignments`, `profileRooms` false |
| group memberships | — | the room of their group | the group's end `memberships` |

A person is a member of a group only with an account (`base:PersonAccount` on the person). The
hooks pass over persons without one and name them in their answer as `withoutAccount`.

`unreadable` in an answer holds two kinds of ids:

- **person ids** of heads or members the hook was given but the module's account cannot read; they
  are not added to a group;
- **group-membership ids** of existing memberships whose member the module's account cannot read
  (a head in a room it does not reach, for example); such a membership is kept, not ended.

A head the module's account cannot read at all does not appear at the end `heads` it reads (the
kernel shows only readable targets), so a head not yet in the group is then neither added nor
named; `syncAccounts` adds them once the account can read them.

## Hooks on departments

- **`departmentRoom`**, after a department is created: creates the room below
  `members/departments` and links it to the department's end `room` in the same order (the end is
  required, so the order would fail without it); creates the group in that room, assigns it
  `members:department-head` at the room with `profileRooms = false`, and puts the heads with an
  account into the group.
- **`syncHeads`**, after a head is linked to or unlinked from `heads`: the department's group holds
  exactly the heads with an account, each once; other memberships of the group end. It creates
  room, group and assignment as well when they are missing, so it may run before or after
  `departmentRoom` in the same order.
- **`closeDepartment`**, a filter hook on leaving `@anyDepartment` (every department; one leaves it
  only when it is deleted). It runs after the delete, because before it the department still lies
  in its room, and gets the deleted department as `old`. It finds the group by the department's id
  in its name, deletes it (its memberships and its assignment end with it), and deletes the room
  the group lies in if that room lies directly below `members/departments`. Without a group it
  takes the room from the end `room` in `old`; but `old` shows only what the deleting identity
  could read, and no user profile of the module reads rooms. So deleting a department whose group
  is missing usually leaves its room behind: the hook then answers `closed: false` with
  `room: null`, and the tenant administrator deletes the room. A leave without a delete changes
  nothing. Before all this it takes the department out of the `departments` of its members, which the kernel
  would otherwise name as the reason not to delete it (`object.referenced`).

## Hooks on members and accounts

- **`guardPerson`**, before `members:Member` is deleted, in the caller's identity: deleting the whole person
  needs `delete` on `base:Person` (`members.person_stays`, 403). The registrar may delete the member part
  and so takes it off the person, but does not delete the person with its account and the parts of other
  modules. Taking the part off (`detach`) passes.
- **`syncMembers`**, after `members:Member` is created or deleted, also when it is attached to or
  detached from an existing person: the person is in the group `members:members` exactly when it
  carries `members:Member` and has an account. Creates the group with its assignment when missing.
  It reads only the person's own group memberships (its end `groupMemberships`), never all
  memberships of the group. When the whole person was deleted, its group memberships ended with it;
  the hook takes the person out of its departments. A person with a `members:Membership` or at the head of
  a department is not deleted (`object.referenced`).
- **`syncAccount`**, after `base:PersonAccount` is created or deleted on a person: for this person,
  the group `members:members` if it is a member, and the groups of all departments it heads. A
  person the module's account cannot read, or one that is neither member nor head, is passed over
  without an error. Like `syncMembers`, it reads only the person's own group memberships, with one
  exception: once the account is gone, the person no longer shows them, so the hook reads all
  memberships of the group `members:members` and of the groups of the departments the person heads. In
  a large association this can exceed the kernel's deadline of 10 s for an order: with 210 members one
  account took about 1 s, ten accounts in one order 9.5 s. So take accounts away one per order; where
  one alone is too slow, detach
  `members:Member` first (the person still shows its memberships), after it the account, and attach
  `members:Member` again. What is not the module's stays: while the person is in a group of others,
  was put into `members:members` by hand without being a member, or holds an assignment directly, the
  kernel refuses to take the account away (`reference.type_lost`).

Hook answers are `{added, removed, withoutAccount, unreadable}` with person ids, and under
`unreadable` the ids described above. The exception is
`closeDepartment`, which answers `{closed, group, room}` with the ids of what it deleted.

## `syncAccounts`

`POST /v1/modules/members/ops/syncAccounts` without parameters rebuilds every group of the module,
as the module's account: the group of all members, and for each department its room, group,
assignment and heads. It is a repair tool, for instance after accounts were created while the module
was not active; in the normal case the hooks keep the groups current.

Only a caller who may create departments in the room `members` may call it, that is the
registrar. The registrar reads no room, not even `members`; the module asks the kernel whether the
caller may create a department there. The kernel answers that question also for a room the caller
cannot read when the component is built against the interface `i3cm:module@0.10.0` or later;
before 0.3.1 the module was built against an earlier interface, and the registrar got
`members.not_allowed`. The operation is `humanOnly`: it grants through the module's account, so an
agent a person invited gets `operation.human_only` (409), as do drones and carriers.

Answer: `{"added": [...], "removed": [...], "withoutAccount": [...], "unreadable": [...]}`
(person ids; `unreadable` as described above).

| Error | Status | When |
|---|---|---|
| `members.no_parameters` | 400 | the body is anything but empty, `null` or an empty object (since 0.3.2; before, any body was ignored) |
| `members.not_allowed` | 422 | the caller may not create departments in the room `members` |

## `myMembership`

`POST /v1/modules/members/ops/myMembership` without parameters answers the caller's own member data.
It is a data source (`dataSource: true`): it only reads, whoever calls it, and every write in it is
refused with `module.read_only`. It reads as the module's account `lookup`, which only reads and
grants nothing, but only the caller's own person
(the identity of the call); it takes no id, so nobody reads another member's data through it.

```json
{
  "firstName": "Alex", "lastName": "Adams", "memberNumber": "M-0042", "salutation": "Dear Alex",
  "departments": ["Rowing", "Sailing"],
  "memberships": [
    { "entryDate": "2019-04-01", "exitDate": "2023-12-31", "feeClass": "Youth",
      "annualFee": { "amount": "40.00", "currency": "EUR" } },
    { "entryDate": "2024-01-01", "exitDate": null, "feeClass": "Adult",
      "annualFee": { "amount": "120.00", "currency": "EUR" } }
  ]
}
```

Departments are sorted by name, memberships by entry date.

| Error | Status | When |
|---|---|---|
| `members.not_a_member` | 404 | the caller's person does not carry `members:Member` |
| `members.no_parameters` | 400 | the body is anything but empty, `null` or an empty object (before 0.3.2, only a non-empty object was refused) |

## `upgrade`

Runs as the module's account on activation of the module and whenever a new version of it comes
into a tenant. It creates the group of all members with its assignment and fills it, and gives
every department its room, group, assignment and heads, in one go per tenant: there are no
sections and no state carried between runs. A second run writes nothing. Until it has run, the
kernel answers the module's operations, and orders that would run its hooks, with
`module.upgrade_pending` (409). After it, the kernel places the members into the rooms of their
departments by the placement rules.

The hook handlers act as the account `system`, which grants, and run only as hooks, so they cannot
be `humanOnly`; `typecat check` warns about each with `operation.grants_without_human`. An agent a
person invited normally holds no `members:registrar` (profiles meant for people are not copied)
and gets `object.not_found` for objects it does not read (`room.unknown` when it creates one), or
`rights.denied` for those it reads; where a tenant administrator assigned it such a profile by hand, the
kernel makes no assignment, group membership or token in its order, and an order that would make
the module change a group fails as a whole with `grant.reserved`.

The upgrade runs within the kernel's deadline of 10 seconds for module code. It reads every member,
every department, every head and every group membership of the module's groups once; a tenant with very many members or departments may exceed the
deadline, and the sync of the module is then retried.

## Errors of all operations

| Error | Status | When |
|---|---|---|
| `members.hook_only` | 400 | a hook handler was called without a hook event |
| `members.person_stays` | 403 | the caller deletes the person of a member without `delete` on `base:Person` |
| `members.missing_id` | 400 | a hook was called without the object's id |
| `members.room_missing` | 409 | a room of the module is missing in the tenant; sync the module again |
| `members.unknown_operation` | 404 | the component was called with an operation it does not know |
