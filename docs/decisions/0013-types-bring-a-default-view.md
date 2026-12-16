# 0013 — Types bring a default view with their icon

- Status: accepted
- Date: 2026-12-16

## Context

Decision [0012](0012-pages-read-and-views-name-icons.md) let the views name the icons and gave the
types only an icon weight. Kernel 0.12.6 lets a type declare a default view (`@defaultView`): its
icon, a description and the views it opens in. Search hits and mixed lists show objects by their
default view, and the search leaves out types without one unless the caller asks for all types. An
icon a view names for a type replaces the type's own one inside that view. The kernel has no icon
for a view's node.

## Decision

1. Every type of the module declares a default view with its icon, and the view whose entry it is
   (`members:Member` has none).
2. The views keep their `icons`; inside a view they replace the type's icon, also for `base:Person`.
3. Icon weights stay: 50 for standalone types, 10 for `members:Member`. The kernel orders the icons
   highest first and weighs `base:Person` 600 and `base:PersonAccount` 300, so the member's icon
   stands behind both.
4. The icon files for views' nodes are dropped.

## Alternatives considered

- **Icons only on the views (as in 0012):** members, memberships and documents would not be found
  by the search unless the caller asks for all types, and would show without an icon in lists.
- **Keeping the files for views' nodes until the kernel names a field:** files in the package that
  nothing uses.

## Consequences

- Point 4 of 0012 is amended: a type carries its icon as well as its icon weight.
- Each type needs the text `members-<Type>--view-description` in every language that names the type.
- The module needs kernel 0.12.6 or later.
