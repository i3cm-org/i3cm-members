# 0010 — Department membership is mutual

- Status: accepted
- Date: 2026-12-05
- Note (2026-12-07): built as decided in 0.3.0.

## Context

Members are placed into department rooms along `Member.departments`; the department side
(`Department.members`) must say the same.

## Decision

1. `Member.departments` is declared mutual, so the kernel keeps both ends in step.

## Consequences

- Extends [0003](0003-department-membership-as-a-reference.md); the reference stays direct.
