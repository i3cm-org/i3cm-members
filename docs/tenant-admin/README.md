# Setting up the members module in a tenant

## Activation

```sh
curl -X POST -H "Authorization: Bearer $TOKEN" $SERVER/v1/modules/members/activate
```

Activating needs the right to grant rights at the root room. It creates the rooms `members` and
`members-board` and the module's profiles.

## Profiles

Give each profile to a group (or an account), except `members:department-head`, which is not to be
assigned yet. Suggested groups are in the last column.

| Profile | Rights | For |
|---|---|---|
| `members:registrar` | reads, writes, creates and deletes members, memberships, fee classes and departments in `members`; reads, writes and creates persons there, but does not delete persons (only their member part); reads persons in the root room, so that accounts there can become department heads | membership office |
| `members:reader` | reads members, memberships, fee classes, departments and persons in `members` | e.g. the treasurer |
| `members:department-head` | nothing yet (see below) | do not assign yet |
| `members:board` | reads, writes, creates and deletes board documents in `members-board` | the board |
| `members:member` | reads the fee classes in `members` | a group of members, optional |

On kernel 0.12 rights carry no conditions; they act at the rooms where a profile is assigned. A
profile that held only conditional rights before is therefore narrower for now:

- `members:department-head` grants nothing for now. Reading a department and its members comes
  with a room per department, which the module will create and give to the department's heads.
- `members:member` replaces `members:self`. For now it only reads the fee classes. Assign it to a
  group of members if you want them to see the fee classes; nothing else depends on it yet. A
  member's own data will come from an operation of the module, not from a right on their person.

Do not assign `members:department-head` yet, and not at the room `members` by hand: once the
profile grants rights again, it would reach every department and every member there.

No profile of the module places objects in rooms or removes them; on kernel 0.12 only accounts of
modules may do that, and the module has no account of its own yet. So nobody can place an existing
person, for example an account in the root room, into the room `members` for now. Create the
persons of the association in the room `members`.

Groups, memberships in groups and the assignment of profiles go through the kernel's API; see the
kernel's [tenant administration](https://github.com/i3cm-org/i3cm-base/blob/main/docs/tenant-admin/README.md)
and [profiles and rights](https://github.com/i3cm-org/i3cm-base/blob/main/docs/tenant-admin/profiles-and-rights.md).

### Moving a tenant to kernel 0.12

The kernel does not carry over assignments of profiles that had a condition. For this module:

- Not carried over: `members:department-head` and `members:self`. Do not assign
  `members:department-head` yet. `members:member` takes the place of `members:self`; assign it if
  you want members to see the fee classes.
- Carried over: `members:registrar`, `members:reader` and `members:board`.

## First steps

1. Activate the module.
2. Create the groups, for example "Membership office" and "Board", and give them the profiles
   above.
3. As the registrar: create the fee classes, then the departments with their heads.
4. Create the persons of the association in the room `members`, add the part `members:Member` to
   them (with a member number) and create their memberships. A part is attached to the existing
   object, for example in an order:
   `{"op": "attach", "id": "<person id>", "type": "members:Member", "values": {"memberNumber": "M-001"}}`
   (or `POST /v1/objects/<person id>/types/members:Member`).
5. Put members into departments by linking `Member.departments`.

The board stores its documents in the room `members-board`; the file is uploaded first and then
assigned to the new document (see the kernel's API documentation on uploads).

## Planned

**Planned** (a proposal, see the decisions 0005 and 0007 to 0010): the module will create and keep a
room and a group for each department, and a group for all members; an upgrade step does the same
for existing departments. A department head gets their rights through the department's group, and
members get the profile `member` through the members' group; members without an account are not in
that group.
Department heads then read members and persons, not memberships or fee classes. The registrar keeps
the departments up to date; the module keeps rooms and groups in step with them.
