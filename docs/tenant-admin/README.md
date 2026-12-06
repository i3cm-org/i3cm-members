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
| `members:registrar` | reads, writes, creates, deletes, places and removes members, memberships, fee classes and departments in `members`; reads, writes, creates, places and removes persons there, but does not delete persons (only their member part); reads persons in the root room, so that accounts there can become department heads | membership office |
| `members:reader` | reads members, memberships, fee classes, departments and persons in `members` | e.g. the treasurer |
| `members:department-head` | in `members`: reads the departments the account heads (`heads = %me`), the members and persons of those departments (`departments.heads = %me`), their memberships (`member.departments.heads = %me`), and all fee classes | department heads |
| `members:board` | reads, writes, creates, deletes, places and removes board documents in `members-board` | the board |
| `members:self` | reads the account's own person and member part (`_id = %me`), its own memberships (`member = %me`) and all fee classes | every member with an account |

Only `members:registrar` writes department heads and department memberships. The rights of
department heads depend on them, so this profile belongs to the membership office and not to
department heads: a department head who could write them could extend their own rights.

Groups, memberships in groups and the assignment of profiles go through the kernel's API; see the
kernel's [tenant administration](https://github.com/i3cm-org/i3cm-base/blob/main/docs/tenant-admin/README.md)
and [profiles and rights](https://github.com/i3cm-org/i3cm-base/blob/main/docs/tenant-admin/profiles-and-rights.md).

## First steps

1. Activate the module.
2. Create the groups, for example "Membership office", "Board" and "Department heads", and give them
   the profiles above.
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
