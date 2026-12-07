# Documentation of the members module

The members module (namespace `members:`) manages the members of an association: persons with
memberships over time, fee classes, departments with their heads, and the board's documents. It
consists of types, views, profiles and texts, and of code (`ops/`) that keeps a room and a group for
each department and a group of all members.

This documentation describes version 0.3.0. It needs a kernel 0.12 with assignments
as objects (`base:Assignment`), placement rules, `assign` on profiles and rights without a room in
profiles; kernel 0.12 candidates without them refuse the module. Changes that wait for later kernel
features are marked **Planned**.

| You want to | Read |
|---|---|
| Understand how the module is built | [architecture.md](architecture.md), then [decisions/](decisions/README.md) for why |
| Look up types, filters and views | [developer/types.md](developer/types.md), [developer/views.md](developer/views.md) |
| Look up operations, hooks and errors | [developer/operations.md](developer/operations.md) |
| Use the module from another module or a program | [developer/interfaces.md](developer/interfaces.md) |
| Build and install the package | [operator/README.md](operator/README.md) |
| Set up a tenant: activation, groups, rights | [tenant-admin/README.md](tenant-admin/README.md) |

The kernel's own documentation explains the concepts used here (types, parts, rooms, profiles,
filters, aspects): see the [i3cm-base documentation](https://github.com/i3cm-org/i3cm-base/tree/main/docs).
