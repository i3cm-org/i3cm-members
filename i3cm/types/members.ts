import { ns, requires, indexed, searchable, unique, mutual, hasContent, noClone, notClonable, defaultView, iconWeight, Ref, Enum, LocalDate, Money } from "@i3cm/lib";
import { Person, Room } from "@i3cm/base";

/**
 * A member of the association. Attached to the person object itself: a person who joins gets this
 * part, there is no second object for the same person. Its icon weighs less than a standalone
 * type's, so it stands behind the icons of the person and its account.
 */
@ns("members") @requires(Person) @noClone @defaultView({ icon: "member.svg" }) @iconWeight(10)
export class Member {
  @unique @indexed @searchable memberNumber!: string;
  /** Salutation for letters, e.g. "Dear Ms Smith". */
  salutation?: string;
  /** Mutual: joining or leaving a department changes the department as well. */
  @mutual departments!: Ref<Department, "members">[];
}

/**
 * A membership over a period: entry, optional exit and fee class. A member may have several over the
 * years (rejoining, change of fee class at the turn of a year). A membership is active in a year when
 * its period overlaps that year. Not clonable: a second one over the same period would charge the fee twice.
 */
@ns("members") @notClonable @defaultView({ icon: "membership.svg", views: ["members:memberships"] }) @iconWeight(50)
export class Membership {
  member!: Ref<Member, "memberships">;
  @indexed entryDate!: LocalDate;
  @indexed exitDate?: LocalDate;
  feeClass!: Ref<FeeClass, "memberships">;
}

/** A fee class with its annual fee. */
@ns("members") @defaultView({ icon: "fee-class.svg", views: ["members:feeClasses"] }) @iconWeight(50)
export class FeeClass {
  @unique @indexed @searchable name!: string;
  annualFee!: Money;
  @indexed active!: boolean;
}

/**
 * A department with its heads. A member may belong to several departments. Each department has a
 * room of its own; only the module's account links it, in the order that creates the department.
 */
@ns("members") @defaultView({ icon: "department.svg", views: ["members:departments"] }) @iconWeight(50)
export class Department {
  @unique @indexed @searchable name!: string;
  heads!: Ref<Person, "headOfDepartments">[];
  /** Not taken over by a clone: the module gives every department a room of its own. */
  @noClone room!: Ref<Room, "department", "0..1">;
}

/** A document of the board: minutes, resolutions and the like. Lives in the board room. */
@ns("members") @hasContent() @defaultView({ icon: "board-document.svg", views: ["members:board"] }) @iconWeight(50)
export class BoardDocument {
  @indexed @searchable title!: string;
  @indexed meetingDate?: LocalDate;
  @indexed kind!: Enum<"minutes" | "resolution" | "other">;
}
