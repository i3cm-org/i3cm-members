# Operating the members module

## Requirements

- An i3cm instance (kernel 0.12) with the module `base`, which every instance has.
- No settings, no secrets and no services of its own: the module is declarative and has no code.

## Package

The module is delivered as a package built by the kernel's `pack.mjs`. Since it has no code, it
packs without a WebAssembly component:

```sh
KERNEL=<checkout of i3cm-base>
(cd $KERNEL/tools/typecat && npm ci)        # once
node $KERNEL/tools/typecat/pack.mjs $KERNEL/types . --version <version> --out dist [--key <signing key>]
```

`dist/` then holds the package `members-<version>.tar.gz`, its signature (if a key was given) and its
registry entry. Keys are made with `pack.mjs keygen`; see *Packaging and signing* in the kernel's
[module documentation](https://github.com/i3cm-org/i3cm-base/blob/main/docs/developer/modules.md).
Before packing, check the types against the kernel:

```sh
node $KERNEL/tools/typecat/typecat.mjs check $KERNEL/types --module .
```

The repository's CI runs this check on every push.

## Installing

Install the package like any module, in a one-shot container on the instance's volumes:

```sh
docker compose -f deploy/compose.yaml run --rm server module install members-<version>.tar.gz
```

The installer checks the signature against the instance's trusted keys. See the kernel's
[operator documentation](https://github.com/i3cm-org/i3cm-base/blob/main/docs/operator/README.md)
for trusted keys, development instances and module sync across several containers.

Installing makes the module available; a tenant administrator activates it per tenant (see
[../tenant-admin/README.md](../tenant-admin/README.md)).

## Upgrades

The module has no upgrade steps yet: a new version replaces the declarations, and the kernel
applies them to the tenant's data as its
[upgrade rules](https://github.com/i3cm-org/i3cm-base/blob/main/docs/operator/README.md#upgrades)
describe.

When a tenant moves to kernel 0.12, the kernel does not carry over assignments of profiles that had
a condition: `members:department-head` and `members:self`. The
[tenant administration guide](../tenant-admin/README.md#moving-a-tenant-to-kernel-012) says what to
do.

**Planned:** the module gets an upgrade hook that creates the rooms and groups of existing
departments and places their members, so that rights keep working after the switch to rights
through rooms. Open question: whether it runs at once or in repeatable steps.
