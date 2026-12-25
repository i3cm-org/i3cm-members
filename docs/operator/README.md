# Operating the members module

## Requirements

- An i3cm instance with kernel 0.13.0-beta.1 or later (`minKernel` in `i3cm/module.ts`) and the module
  `base`; an older kernel refuses to install the package (`module.kernel_too_old`). The way back to an earlier kernel is closed (see the kernel's release notes).
- No settings, no secrets and no services of its own. The module's code runs inside the kernel as a
  WebAssembly component.

## Building

The code is a Cargo workspace in `ops/` with two crates:

| Crate | Content |
|---|---|
| `members-logic` | the operations and hooks in plain Rust, written against a small `Host` trait and tested against a kernel in memory |
| `members-ops` | the component for the kernel's WIT world `i3cm:module@0.12.0` (`ops/wit/module.wit`); it dispatches by operation name to the logic crate |

```sh
cd ops
cargo test -p members-logic
cargo build --release --target wasm32-wasip2 -p members-ops
```

The build needs Rust with the target `wasm32-wasip2`. The repository's CI runs formatting, clippy,
the tests, the WebAssembly build and the type check against the kernel on every push, from the
shared workflows of i3cm-org.

`ops/wit/module.wit` is a copy of the kernel's interface file at the kernel version named in its
first line; it is not edited here. The CI's lint step (`.github/check-wit.sh`) fails unless the
workflow's `kernel-ref` is `v<minKernel>`, the kernel checkout is at that tag, the copy's header
comment names that tag, and the copy from its `package` line on equals `wit/module.wit` of the
kernel at that tag. When `minKernel` rises, update the copy, its header comment and `kernel-ref`
together.

## Package

```sh
KERNEL=<checkout of i3cm-base>
(cd $KERNEL/tools/typecat && npm ci)        # once
node $KERNEL/tools/typecat/typecat.mjs check $KERNEL/types --module .
node $KERNEL/tools/typecat/pack.mjs $KERNEL/types . \
     --wasm ops/target/wasm32-wasip2/release/members_ops.wasm --version <version> --out dist \
     [--key <signing key>]
```

The package holds the browser code of the pages (`ui/members/`) and the checked icons of
`i3cm/ui/icons/` (`ui/members/icons/`, served under `/v1/ui/modules/members/icons/`). The module needs
kernel 0.13.0-beta.1 or later (`minKernel`); an older kernel refuses to install the package
(`module.kernel_too_old`). The server lists the pages (`GET /v1/ui/pages`) and the frame places
them by level.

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

Install 0.6.0 together with the kernel, right after it reaches 0.13.0-beta.1: with 0.5.1 on that kernel a department
with members cannot be deleted.

A new version replaces the declarations, and the kernel applies them to the tenant's data as its
[upgrade rules](https://github.com/i3cm-org/i3cm-base/blob/main/docs/operator/README.md#upgrades)
describe. Then the kernel runs the module's `upgrade` hook once per tenant, as the module's account,
in the order that brings the version into the tenant:

- From an earlier version to 0.3.0 it creates the group of all members, and for every department its
  room, group and the assignment of `members:department-head`, and puts heads and members with an
  account into their groups. The kernel's placement rules then place the members into the rooms of
  their departments. A second run changes nothing.
- From 0.3.0 or later to a later version (0.3.x to 0.6.x) it finds everything in place and writes
  nothing.
- It runs in one go per tenant, within the kernel's 10-second deadline for module code. If it fails
  (for example because the deadline is exceeded in a very large tenant), the kernel leaves the
  module's sync of that tenant undone and retries it; until it has run, the module's operations
  answer `module.upgrade_pending` (409).

When a tenant moves to kernel 0.12, the kernel does not carry over assignments of profiles that had
a condition: `members:department-head` and `members:self`. `i3cm-server upgrade-012` lists them as
`dropped`, and `upgrade-012 --finish` waits until the operator accepts that
(`--accept-dropped <tenant>`). With 0.3.0 the module assigns `department-head` and `member` itself. The
[tenant administration guide](../tenant-admin/README.md#moving-a-tenant-to-kernel-012-and-members-030)
says what is left to do by hand.
