# Operating the members module

## Requirements

- An i3cm instance (kernel 0.12) with the module `base`. This version needs a kernel 0.12 with assignments as objects, placement rules, `assign` on
  profiles and rights without a room in profiles; kernel 0.12 candidates without them refuse the
  module.
- No settings, no secrets and no services of its own. The module's code runs inside the kernel as a
  WebAssembly component.

## Building

The code is a Cargo workspace in `ops/` with two crates:

| Crate | Content |
|---|---|
| `members-logic` | the operations and hooks in plain Rust, written against a small `Host` trait and tested against a kernel in memory |
| `members-ops` | the component for the kernel's WIT world `i3cm:module@0.8.0` (`ops/wit/module.wit`); it dispatches by operation name to the logic crate |

```sh
cd ops
cargo test -p members-logic
cargo build --release --target wasm32-wasip2 -p members-ops
```

The build needs Rust with the target `wasm32-wasip2`. The repository's CI runs formatting, clippy,
the tests, the WebAssembly build and the type check against the kernel on every push, from the
shared workflows of i3cm-org.

`ops/wit/module.wit` is a copy of the kernel's interface file at the kernel version named in its
first line; it is not edited here.

## Package

```sh
KERNEL=<checkout of i3cm-base>
(cd $KERNEL/tools/typecat && npm ci)        # once
node $KERNEL/tools/typecat/typecat.mjs check $KERNEL/types --module .
node $KERNEL/tools/typecat/pack.mjs $KERNEL/types . \
     --wasm ops/target/wasm32-wasip2/release/members_ops.wasm --version <version> --out dist \
     [--key <signing key>]
```

The package holds the browser code of the pages (`ui/members/`) and the icons (`i3cm/ui/icons/`,
served as `ui/icons/`). Pages, icons on views, icon weights on types and the colour start need a
kernel later than 0.12.0: kernel 0.12.0 has no pages (`pages`, `GET /v1/ui/pages`), its type check
refuses `icons` and `@iconWeight`, and its packer does not take `i3cm/ui/icons/` into the package.
This state is therefore checked and packed only against a kernel that has them. The server of such a
kernel lists the pages (`GET /v1/ui/pages`); its frame opens only a module's page `main`.

`<version>` is the module's version, the same as `module.version` in `i3cm/module.ts` and the
version of the Cargo workspace; the kernel runs the module's `upgrade` hook when it rises.
`dist/` then holds the package `members-<version>.tar.gz`, its signature (if a key was given) and its
registry entry. Keys are made with `pack.mjs keygen`; see *Packaging and signing* in the kernel's
[module documentation](https://github.com/i3cm-org/i3cm-base/blob/main/docs/developer/modules.md).

On a tag `v<version>` the CI packs the module the same way, and the shared release workflow signs
it with the organisation's key and publishes it.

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

A new version replaces the declarations, and the kernel applies them to the tenant's data as its
[upgrade rules](https://github.com/i3cm-org/i3cm-base/blob/main/docs/operator/README.md#upgrades)
describe. Then the kernel runs the module's `upgrade` hook once per tenant, as the module's account,
in the order that brings the version into the tenant:

- From an earlier version to 0.3.0 it creates the group of all members, and for every department its
  room, group and the assignment of `members:department-head`, and puts heads and members with an
  account into their groups. The kernel's placement rules then place the members into the rooms of
  their departments. A second run changes nothing.
- It runs in one go per tenant, within the kernel's 10-second deadline for module code. If it fails
  (for example because the deadline is exceeded in a very large tenant), the kernel leaves the
  module's sync of that tenant undone and retries it; until it has run, the module's operations
  answer `module.upgrade_pending` (409).

When a tenant moves to kernel 0.12, the kernel does not carry over assignments of profiles that had
a condition: `members:department-head` and `members:self`. With 0.3.0 the module assigns
`department-head` and `member` itself. The
[tenant administration guide](../tenant-admin/README.md#moving-a-tenant-to-kernel-012-and-members-030)
says what is left to do by hand.
