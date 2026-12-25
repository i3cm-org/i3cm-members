# Architecture decisions

Decisions that shape the members module, in the format of MADR (Markdown Architectural Decision
Records). A record is never rewritten in substance: a later decision supersedes it and the old record
points to its successor. New records start from [the template](0000-template.md).

| Record | Decision | Status |
|---|---|---|
| [0001](0001-member-is-a-part-of-the-person.md) | A member is a part of the person, not an object of its own | accepted |
| [0002](0002-memberships-are-periods.md) | Memberships are periods, not a status of the member | accepted |
| [0003](0003-department-membership-as-a-reference.md) | Department membership is a direct reference | accepted |
| [0004](0004-board-as-room-and-group.md) | The board is a room and a group, not a type | accepted |
| [0005](0005-departments-as-rooms.md) | Each department gets a room of its own (kernel 0.12) | accepted |
| [0006](0006-only-the-registrar-writes-departments.md) | Only the registrar writes departments, heads and department membership | accepted |
| [0007](0007-own-data-through-an-operation.md) | Members read their own data through an operation (kernel 0.12) | accepted |
| [0008](0008-department-heads-read-members-only.md) | Department heads read members, not memberships or fee classes (kernel 0.12) | accepted |
| [0009](0009-module-acts-through-its-own-account.md) | The module acts through its own account (kernel 0.12) | accepted |
| [0010](0010-department-membership-is-mutual.md) | Department membership is mutual (kernel 0.12) | accepted |
| [0011](0011-narrower-profiles-until-rooms-exist.md) | Narrower profiles until the rooms exist (kernel 0.12) | accepted, point 1 superseded by 0005 and 0007 |
| [0012](0012-pages-read-and-views-name-icons.md) | Pages only read; views name the icons, types carry the weight | accepted, point 4 amended by 0013, point 1 by 0015 |
| [0013](0013-types-bring-a-default-view.md) | Types bring a default view with their icon | accepted |
| [0014](0014-own-data-through-an-account-that-grants-nothing.md) | Own data through an account that grants nothing; repair only by a person | accepted |
| [0015](0015-my-membership-is-a-settings-page.md) | "My membership" is a page of one's own settings | accepted |
| [0016](0016-deleting-and-cloning.md) | What may be deleted while it is used, and what a clone takes over | accepted |
