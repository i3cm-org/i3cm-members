# Views and UI templates

Source: `i3cm/aspects/members.ts` and `i3cm/ui/members.html`. Texts are available in English and
German (`i3cm/i18n/{de,en}.ftl`).

| View | Entry | Shows |
|---|---|---|
| `departments` ("Departments") | all departments | name and member count; below each department its members in a folder, its heads in a tab. A member shows last name, first name and member number, with tabs for memberships (entry, exit) and departments. |
| `memberships` ("Current memberships") | memberships matching `@current`, grouped by year of entry | entry and exit date; member and fee class in tabs |
| `feeClasses` ("Fee classes") | all fee classes | name, annual fee, active flag and number of memberships |
| `board` ("Board documents") | all board documents, grouped by year of the meeting | title, meeting date and kind; the content as a file |

What a view shows is limited by the reader's rights. A department head sees only the departments
they lead and their members, without memberships: the tabs `memberships` are empty for them.

## UI templates

| Template | Shows |
|---|---|
| `departments` / `members:Member` | the member number |
| `board` / `members:BoardDocument` | kind and meeting date |
| page `my-membership` | the component `<members-my-membership>` |
| page `setup` | the component `<members-setup>` |

The module has no buttons.

## Pages

Declared in `pages` of `i3cm/module.ts`; the body of each page is a template
`<template data-page="members" data-name="…">` in `i3cm/ui/members.html`, its title the text
`members-page-<name>`. The browser code is `i3cm/ui/members.ts`.

| Page | Level | `requires` | Component | Reads |
|---|---|---|---|---|
| `my-membership` | `self` | profile `member` | `<members-my-membership>` | `POST /v1/modules/members/ops/myMembership`; a caller without the member part gets a note instead of `members.not_a_member` |
| `setup` | `moduleadmin` | profile `registrar` | `<members-setup>` | the lists of `members:FeeClass` and `members:Department`, and the end `heads` of each department |

Both pages only read. Names in them link to the object in the frame (`objectHref`), where it is
changed with the rights of the caller. The server lists both (`GET /v1/ui/pages`), and the
kernel's frame places them by level: `my-membership` in the person menu (from kernel 0.13 a tab of
"My settings"), `setup` under **Administration** in the tree. The module declares no work page and
so no `main`: the name stays free for the work view "Members" planned with the kernel's short form
for work views (0.13), which `#p=members` will then open
([decision 0015](../decisions/0015-my-membership-is-a-settings-page.md)).

## Icons

Each type has a default view (`@defaultView`, [types.md](types.md#icon-weights)) with its icon and
the view whose entry it is; search hits and mixed lists show it, with the description
`members-<Type>--view-description`. Each view also names an icon per type it shows; inside the view
it replaces the type's own one. An object with several types shows the icons side by side, ordered
by the types' icon weight, highest first. The files are in `i3cm/ui/icons/`; the packer carries them
in the package as `ui/members/icons/`.

| Type | Default view icon | Opens in |
|---|---|---|
| `members:Member` | `member.svg` | — |
| `members:Membership` | `membership.svg` | `memberships` |
| `members:FeeClass` | `fee-class.svg` | `feeClasses` |
| `members:Department` | `department.svg` | `departments` |
| `members:BoardDocument` | `board-document.svg` | `board` |


| View | `icons` |
|---|---|
| `departments` | `members:Department` `department.svg`, `members:Member` `member.svg`, `base:Person` `person.svg` |
| `memberships` | `members:Membership` `membership.svg`, `members:Member` `member.svg`, `members:FeeClass` `fee-class.svg`, `base:Person` `person.svg` |
| `feeClasses` | `members:FeeClass` `fee-class.svg` |
| `board` | `members:BoardDocument` `board-document.svg` |

A view's node has no icon of its own in the kernel. The files use only the elements and attributes
the kernel allows for icons, no references outside the file, and as colour only `currentColor` and
`none`.

## Colour

`color = { start: 3 }` in `i3cm/module.ts`: the module's first colour on the colour circle of the
tenant's scheme. Templates and icons carry no fixed colour values. The templates mark no classes
for states: the kernel's colour scheme names none yet.

Pages, default views, icons, icon weights and the colour start number are in the kernel from
0.12.6; the module needs 0.13.0 (`minKernel` in `i3cm/module.ts`).
