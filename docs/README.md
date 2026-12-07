# Documentation of the members module

The members module (namespace `members:`) manages the members of an association: persons with
memberships over time, fee classes, departments with their heads, and the board's documents. It is
declarative only: types, views, profiles and texts, no code of its own.

This documentation describes the state of `main`, built against kernel 0.12: profiles without
conditions, and no placing or removing by user profiles. `main` is ahead of the last release v0.1.0.
The further changes for kernel 0.12 are marked **Planned**; they are proposals until the
module's version for kernel 0.12 is released, and points not yet settled are marked as open
questions.

| You want to | Read |
|---|---|
| Understand how the module is built | [architecture.md](architecture.md), then [decisions/](decisions/README.md) for why |
| Look up types, filters and views | [developer/types.md](developer/types.md), [developer/views.md](developer/views.md) |
| Use the module from another module or a program | [developer/interfaces.md](developer/interfaces.md) |
| Build and install the package | [operator/README.md](operator/README.md) |
| Set up a tenant: activation, groups, rights | [tenant-admin/README.md](tenant-admin/README.md) |

The kernel's own documentation explains the concepts used here (types, parts, rooms, profiles,
filters, aspects): see the [i3cm-base documentation](https://github.com/i3cm-org/i3cm-base/tree/main/docs).
