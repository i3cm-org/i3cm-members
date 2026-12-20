# 0015 — "My membership" is a page of one's own settings

- Status: accepted
- Date: 2026-12-20
- Amends: point 1 of [0012](0012-pages-read-and-views-name-icons.md)

## Context

The kernel's frame is to change: modules register entries, and the frame decides where they appear
([decision 0048 of the kernel](https://github.com/i3cm-org/i3cm-base/blob/main/docs/decisions/0048-modules-register-entries-the-frame-decides-how-they-behave.md)).
A work view, a row of the sidebar, is an activity, something a person does; the person's own data
are a tab of "My settings", a page of the level `self`. "My membership" only shows the caller's own
member data. As the work page `main` it took a button in the header, and with 0.13 it would take a
row of the sidebar, for every member, without being an activity.

Every page has the address `#p=<module>/<page>`; `#p=<module>` means `#p=<module>/main`. Since kernel
0.12.7 the frame opens pages by the name the server lists, so a module no longer needs a page `main`
for its link to open something.

## Decision

1. "My membership" is a page of the level `self`, for holders of `members:member`, as before.
2. It is named `my-membership`: the name says what it shows, and `main` stays free for the work view
   of the module.
3. The module has no work page for now. A work view "Members", to be named `main`, waits for the
   kernel's short form for work views (0.13).

## Alternatives considered

- **Keep the name `main` at the level `self`:** links to it would stay valid, but `#p=members` would
  open a settings page, and the work view planned later would need another name than the one the
  module's address opens.
- **Keep it a work page:** a row of the sidebar for every member that is no activity.

## Consequences

- The frame of kernel 0.12.8 shows the page in the person menu; from 0.13 it is a tab of "My
  settings".
- Links to `#p=members` and `#p=members/main` show "This page is not available." until the work view
  exists; the new address is `#p=members/my-membership`. Nothing else stores the name: no data and
  no rights change.
- The text key is `members-page-my-membership`; `members-page-main` is gone.
