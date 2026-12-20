# 0012 — Pages only read; views name the icons, types carry the weight

- Status: accepted; point 4 amended by [0013](0013-types-bring-a-default-view.md), point 1 by
  [0015](0015-my-membership-is-a-settings-page.md)
- Note (2026-12-16): on kernel 0.12.6 the server lists both pages; its frame does not read that
  list yet, shows a header button per page template and opens the first template, `main`.
- Note (2026-12-20): from kernel 0.12.7 the frame reads the list and places the pages by level.
- Date: 2026-12-08

## Context

The kernel lets a module declare pages per level of its frame, and the colour scheme brings icons
and a colour per module. The module needs a page for members to see their own data and one for the
registrar to set up fee classes and departments, and icons that work when one object carries
several types (a person who is a member).

## Decision

1. The work page is named `main`: the link to a module opens `main`, and the frame opens no other
   name yet. Its title is "My membership"; it is shown to holders of `members:member`.
2. The module administration page `setup` is shown to holders of `members:registrar`.
3. Both pages only read. They link to the objects; changes are made in the views, with the rights
   of the caller, so the pages add no second way to write.
4. Each view names the icon of every type it shows, also for `base:Person`. A type carries only its
   icon weight: 50 for standalone types, 10 for `members:Member`, so the member's icon stands
   behind the person's.
5. The module's first colour on the scheme's circle is 3. Templates and icons carry no fixed colour
   values; icons use `currentColor` only.

## Alternatives considered

- **A work page `my-membership`:** the frame would not open it, and the link to the module would
  lead nowhere.
- **Editing forms on the setup page:** a second way to write next to the views, with its own checks
  to keep in step.
- **An icon on each type:** a view could not choose its own icon for a type of another module.

## Consequences

- Members with an account find their data on the module's main page.
- The server lists the page `setup`; until the frame places pages from that list, its header button
  opens `main` (see the note above).
- Icons, icon weights and the colour start number need kernel 0.12.6 or later.
