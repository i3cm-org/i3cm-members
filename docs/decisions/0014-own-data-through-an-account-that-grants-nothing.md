# 0014 — Own data through an account that grants nothing; repair only by a person

- Status: accepted
- Date: 2026-12-16

## Context

Since kernel 0.12.3 a person may invite agents with a copy of their rights, never with `grant`.
`typecat check` warns (`operation.grants_without_human`) about every operation that acts as a
carrier whose profiles grant and that is not `humanOnly`, because an agent could start it. The
module's account `system` grants: it makes the groups' memberships and assignments. `myMembership`
([0007](0007-own-data-through-an-operation.md)) only reads but acted through that account;
`syncAccounts` grants and can be called by request; the hook handlers grant and run only as hooks,
and a hook's operation cannot be `humanOnly`.

## Decision

1. A second carrier `lookup` with the profile `lookup` reads the module's types in `members` and
   persons in the root room, and grants nothing. `myMembership` acts through it.
2. `syncAccounts` is `humanOnly`: only a person starts it, not an agent, drone or carrier.
3. The hook handlers keep acting as `system`; their warning stays. An agent a person invited holds
   no profile meant for people unless a tenant administrator assigned it by hand; then the kernel
   makes no assignment, membership or token in its order, and an order that would make a hook
   change a group fails as a whole with `grant.reserved`.
5. `lookup` reads persons in the root room: a member's person may lie there, and the caller usually
   has no right on their own person (`base:self` acts only in the personal room).
4. `system` stays the first carrier: lifecycle hooks and placement rules act as it.

## Alternatives considered

- **`myMembership` as `humanOnly`:** silences the warning but keeps reading through an account that
  may grant, and refuses agents a read the person may do.
- **Hook handlers without a carrier:** the person or agent writing a department would need `grant`
  on groups and assignments themselves.

## Consequences

- Every tenant has a second account of the module.
- An agent a person invited cannot create departments, change heads or make persons with an
  account members, even where an administrator gave it `members:registrar`; the person does that.
  Agents no person invited are not affected.
- `typecat check` warns for the five hook handlers, and only for them.
