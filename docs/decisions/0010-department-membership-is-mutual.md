# 0010 — Department membership is mutual

- Status: proposed
- Date: 2026-12-05

## Context

Members are placed into department rooms along `Member.departments`; the department side
(`Department.members`) must say the same.

## Decision

1. `Member.departments` is declared mutual, so the kernel keeps both ends in step.

## Consequences

- Extends [0003](0003-department-membership-as-a-reference.md); the reference stays direct.
