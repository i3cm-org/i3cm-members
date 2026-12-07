# Setting up the members module in a tenant

## Activation

```sh
curl -X POST -H "Authorization: Bearer $TOKEN" $SERVER/v1/modules/members/activate
```

Activating needs the right to grant rights at the root room. It creates the rooms `members` and
`members-board` and the module's profiles.

## Profiles

Give each profile to a group (or an account). Suggested groups are in the last column.

| Profile | Rights | For |
|---|---|---|
| `members:registrar` | reads, writes, creates and deletes members, memberships, fee classes and departments in `members`; reads, writes and creates persons there, but does not delete persons (only their member part); reads persons in the root room, so that accounts there can become department heads | membership office |
| `members:reader` | reads members, memberships, fee classes, departments and persons in `members` | e.g. the treasurer |
| `members:department-head` | reads the departments in `members`; nothing else yet (see below) | department heads |
| `members:board` | reads, writes, creates and deletes board documents in `members-board` | the board |
| `members:member` | reads the fee classes in `members` | every member with an account |

On kernel 0.12 rights carry no conditions; they act at the rooms where a profile is assigned. A
profile that held only conditional rights before is therefore narrower for now:

- `members:department-head` no longer reaches the members of a department. That comes with a room
  per department, which the module will create and give to the department's heads.
- `members:member` replaces `members:self`. A member's own data will come from an operation of the
  module, not from a right on their person.

Assignments of `members:department-head` and `members:self` are not carried over when a tenant moves
to kernel 0.12. Do not assign `members:department-head` at the room `members` by hand to make up for
it: it would then reach every department, and later every member there.

No profile of the module places objects in rooms or removes them; only the module's own account may
do that on kernel 0.12.

Groups, memberships in groups and the assignment of profiles go through the kernel's API; see the
kernel's [tenant administration](https://github.com/i3cm-org/i3cm-base/blob/main/docs/tenant-admin/README.md)
and [profiles and rights](https://github.com/i3cm-org/i3cm-base/blob/main/docs/tenant-admin/profiles-and-rights.md).

## First steps

1. Activate the module.
2. Create the groups, for example "Membership office" and "Board", and give them the profiles
   above.
3. As the registrar: create the fee classes, then the departments with their heads.
4. Add the part `members:Member` to the persons of the association (with a member number) and create
   their memberships. A part is attached to the existing object, for example in an order:
   `{"op": "attach", "id": "<person id>", "type": "members:Member", "values": {"memberNumber": "M-001"}}`
   (or `POST /v1/objects/<person id>/types/members:Member`).
5. Put members into departments by linking `Member.departments`.

The board stores its documents in the room `members-board`; on kernel 0.11 the file is uploaded first
and then assigned to the new document (see the kernel's API documentation on uploads).

## Planned for kernel 0.12

**Planned** (a proposal, see the decisions 0005 and 0007 to 0010): rights come only from rooms. The module will create and keep a room and a group for
each department, and a group for all members; an upgrade step does the same for existing
departments. A department head gets their rights through the department's group, and members get the
profile `member` through the members' group; members without an account are not in that group.
Department heads then read members and persons, not memberships or fee classes. The registrar keeps the departments up to date; the
module keeps rooms and groups in step with them.
