import type { ProfileDef, FilterDef } from "@i3cm/lib";

export const module = { name: "members", requires: ["base"] };
/** `members` holds members, memberships, fee classes and departments; `members-board` the board's documents. */
export const rooms: string[] = ["members", "members-board"];
export const profiles: ProfileDef[] = [
  /** Maintains members, memberships, fee classes and departments. Only this profile writes department
   *  heads and department memberships, because the department-head rights depend on them. Persons of
   *  the association live in the members room; the registrar does not delete persons, only their
   *  member part. */
  { name: "registrar",
    selfService: "the membership office administers departments and memberships; department heads do not get this profile",
    rights: [
    { sign: "+", art: ["read", "write", "create", "delete"], types: ["members:Member", "members:Membership", "members:FeeClass", "members:Department"], room: "members" },
    { sign: "+", art: ["read", "write", "create"], types: ["base:Person"], room: "members" },
    /** Persons outside the members room, e.g. accounts in root, can be linked as department heads. */
    { sign: "+", art: ["read"], types: ["base:Person"], room: "root" },
    { sign: "+", art: ["place", "remove"], types: ["members:Member", "members:Membership", "members:FeeClass", "members:Department", "base:Person"], room: "members" } ] },
  /** Reads members, memberships and fee classes, e.g. for a treasurer. */
  { name: "reader", rights: [
    { sign: "+", art: ["read"], types: ["members:Member", "members:Membership", "members:FeeClass", "members:Department", "base:Person"], room: "members" } ] },
  /** A department head sees the members of the departments they lead, and their memberships. */
  { name: "department-head", rights: [
    { sign: "+", art: ["read"], types: ["members:Department"], room: "members", when: "heads = %me" },
    { sign: "+", art: ["read"], types: ["members:Member"], room: "members", when: "departments.heads = %me" },
    { sign: "+", art: ["read"], types: ["base:Person"], room: "members", when: "departments.heads = %me" },
    { sign: "+", art: ["read"], types: ["members:Membership"], room: "members", when: "member.departments.heads = %me" },
    { sign: "+", art: ["read"], types: ["members:FeeClass"], room: "members" } ] },
  /** The board reads and writes the board documents. Give it to the tenant's group "Board". */
  { name: "board", rights: [
    { sign: "+", art: ["read", "write", "create", "delete"], types: ["members:BoardDocument"], room: "members-board" },
    { sign: "+", art: ["place", "remove"], types: ["members:BoardDocument"], room: "members-board" } ] },
  /** A member reads their own person, membership number and memberships, and the fee classes. */
  { name: "self", rights: [
    { sign: "+", art: ["read"], types: ["base:Person", "members:Member"], room: "members", when: "_id = %me" },
    { sign: "+", art: ["read"], types: ["members:Membership"], room: "members", when: "member = %me" },
    { sign: "+", art: ["read"], types: ["members:FeeClass"], room: "members" } ] },
];
export const filters: Record<string, FilterDef> = {
  /** Memberships that have not ended. */
  current: { type: "members:Membership", where: "exitDate.empty() or exitDate >= today()" },
  /** Fee classes in use for new memberships. */
  activeFeeClass: { type: "members:FeeClass", where: "active = true" },
};
