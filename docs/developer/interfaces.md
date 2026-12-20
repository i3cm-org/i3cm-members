# Interfaces

Other modules and programs use the module through its types, its named filters, its operations
([operations.md](operations.md)) and the kernel's API.

## Through the API

Everything goes through the kernel's REST API with the caller's rights. With `SERVER` the base
address and `H="Authorization: Bearer $TOKEN"`:

```sh
curl -H "$H" $SERVER/v1/types/members:Membership          # the type definition
curl -s -G -H "$H" $SERVER/v1/types/members:Membership/objects --data-urlencode "where=@current"   # current memberships
```

To make a person a member, add the part `members:Member` to the existing person object rather than
creating a new object. To record a change of fee class, end the current membership with an exit date
and create a new one, which keeps the history of fee classes intact.

## For other modules

A module that requires `members` may:

- reference its types, for example a part on `members:FeeClass` or a reference to
  `members:Membership`;
- use the named filters `@current` and `@activeFeeClass`;
- include its profiles, for example `members:reader`, in its own profiles (`includes`);
- read a member's own data with the data source `members:myMembership` (`call-data`), in the
  caller's identity (the operation itself reads as the module's account `lookup`).

`members` itself knows no other module. Links to other domains belong in the module that needs
them. One example is the link from a fee class to a revenue account in accounting: it is a part
that a customizing module puts on `members:FeeClass` (with `@imprintsOn`, so every fee class carries
it), and `members` stays unchanged.

### Stable names

The type names, attribute names, reference ends (`members`, `memberships`, `headOfDepartments`,
`room`, `department`), filter names (except `@anyDepartment`, which is internal to a hook), profile
names, operation names, page names (`my-membership`, `setup`; `main` up to 0.3.2) and the group
names `members:members` and `members:department:<id>` are the module's interface: modules that
require `members` depend on them. Until version 1.0 they may still change (see the notice in the
README).
