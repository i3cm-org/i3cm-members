import type { ProfileDef, FilterDef } from "@i3cm/lib";

export const module = { name: "members", requires: ["base"] };
/** `members` holds members, memberships, fee classes and departments; `members-board` the board's documents. */
export const rooms: string[] = ["members", "members-board"];
export const profiles: ProfileDef[] = [
  /** Maintains members, memberships, fee classes and departments. Persons of the association live in
   *  the members room; the registrar does not delete persons, only their member part. */
  { name: "registrar", rights: [
    { sign: "+", art: ["read", "write", "create", "delete"], types: ["members:Member", "members:Membership", "members:FeeClass", "members:Department"], room: "members" },
    { sign: "+", art: ["read", "write", "create"], types: ["base:Person"], room: "members" },
    /** Persons outside the members room, e.g. accounts in root, can be linked as department heads. */
    { sign: "+", art: ["read"], types: ["base:Person"], room: "root" } ] },
  /** Reads members, memberships and fee classes, e.g. for a treasurer. */
  { name: "reader", rights: [
    { sign: "+", art: ["read"], types: ["members:Member", "members:Membership", "members:FeeClass", "members:Department", "base:Person"], room: "members" } ] },
  /** A department head reads the departments. Reading the members of their own departments comes
   *  with a room per department; until then this profile reaches no member. */
  { name: "department-head", rights: [
    { sign: "+", art: ["read"], types: ["members:Department"], room: "members" } ] },
  /** The board reads and writes the board documents. Give it to the tenant's group "Board". */
  { name: "board", rights: [
    { sign: "+", art: ["read", "write", "create", "delete"], types: ["members:BoardDocument"], room: "members-board" } ] },
  /** A member reads the fee classes. A member's own data come from an operation of the module. */
  { name: "member", rights: [
    { sign: "+", art: ["read"], types: ["members:FeeClass"], room: "members" } ] },
];
export const filters: Record<string, FilterDef> = {
  /** Memberships that have not ended. */
  current: { type: "members:Membership", where: "exitDate.empty() or exitDate >= today()" },
  /** Fee classes in use for new memberships. */
  activeFeeClass: { type: "members:FeeClass", where: "active = true" },
};
