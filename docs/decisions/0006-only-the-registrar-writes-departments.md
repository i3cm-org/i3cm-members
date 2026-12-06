# 0006 — Only the registrar writes departments, heads and department membership

- Status: accepted
- Date: 2026-11-27

## Context

The rights of department heads depend on the data: who heads a department and who belongs to it. A
person who can write that data can widen their own rights.

## Decision

1. Only the profile `members:registrar` writes departments, their heads and department membership.
2. The profile is meant for the membership office; department heads do not get it.

## Alternatives considered

- **Department heads maintain their own departments:** they could add themselves as heads of other
  departments or move members in to read them.

## Consequences

- Changes to departments go through the membership office.
