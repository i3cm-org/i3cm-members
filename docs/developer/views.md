# Views and UI templates

Source: `i3cm/aspects/members.ts` and `i3cm/ui/members.html`. Texts are available in English and
German (`i3cm/i18n/{de,en}.ftl`).

| View | Entry | Shows |
|---|---|---|
| `departments` ("Departments") | all departments | name and member count; below each department its members in a folder, its heads in a tab. A member shows last name, first name and member number, with tabs for memberships (entry, exit) and departments. |
| `memberships` ("Current memberships") | memberships matching `@current`, grouped by year of entry | entry and exit date; member and fee class in tabs |
| `feeClasses` ("Fee classes") | all fee classes | name, annual fee, active flag and number of memberships |
| `board` ("Board documents") | all board documents, grouped by year of the meeting | title, meeting date and kind; the content as a file |

What a view shows is limited by the reader's rights. A department head will see only the
departments they lead, once each department has a room of its own; for now the profile grants
nothing.

## UI templates

| Template | Shows |
|---|---|
| `departments` / `members:Member` | the member number |
| `board` / `members:BoardDocument` | kind and meeting date |

The module has no buttons and no browser code.

## Planned for kernel 0.12

**Planned:** pages per level (person, account, data) as the kernel's frame offers them, and icons and colours for
the views and types.
