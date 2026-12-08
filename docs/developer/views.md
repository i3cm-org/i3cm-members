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
| page `main` | the component `<members-my-membership>` |
| page `setup` | the component `<members-setup>` |

The module has no buttons.

## Pages

Declared in `pages` of `i3cm/module.ts`; the body of each page is a template
`<template data-page="members" data-name="…">` in `i3cm/ui/members.html`, its title the text
`members-page-<name>`. The browser code is `i3cm/ui/members.ts`.

| Page | Level | `requires` | Component | Reads |
|---|---|---|---|---|
| `main` | `work` | profile `member` | `<members-my-membership>` | `POST /v1/modules/members/ops/myMembership`; a caller without the member part gets a note instead of `members.not_a_member` |
| `setup` | `moduleadmin` | profile `registrar` | `<members-setup>` | the lists of `members:FeeClass` and `members:Department`, and the end `heads` of each department |

Both pages only read. Names in them link to the object in the frame (`objectHref`), where it is
changed with the rights of the caller. The server of a kernel later than 0.12.0 lists both (`GET
/v1/ui/pages`); its frame does not read that list yet and opens only `main`.

## Icons

Each view names an icon per type it shows; an object with several types shows the icons side by
side, ordered by the types' icon weight ([types.md](types.md#icon-weights)). The files are in
`i3cm/ui/icons/`.

| View | `icons` |
|---|---|
| `departments` | `members:Department` `department.svg`, `members:Member` `member.svg`, `base:Person` `person.svg` |
| `memberships` | `members:Membership` `membership.svg`, `members:Member` `member.svg`, `members:FeeClass` `fee-class.svg`, `base:Person` `person.svg` |
| `feeClasses` | `members:FeeClass` `fee-class.svg` |
| `board` | `members:BoardDocument` `board-document.svg` |

The node of each view has an icon of its own, `view-<view>.svg`; the kernel has no field to name it
yet. The files use only the elements and attributes the kernel allows for icons, no references
outside the file, and as colour only `currentColor` and `none`.

## Colour

`color = { start: 3 }` in `i3cm/module.ts`: the module's first colour on the colour circle of the
tenant's scheme. Templates and icons carry no fixed colour values.

Pages, icons on views, icon weights on types and the colour start need a kernel later than 0.12.0:
kernel 0.12.0 has no pages (`pages`, `GET /v1/ui/pages`), its type check refuses `icons` and
`@iconWeight`, and its packer does not take `i3cm/ui/icons/` into the package. This state is
therefore checked and packed only against a kernel that has them.