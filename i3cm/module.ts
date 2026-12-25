import type { ProfileDef, FilterDef, OperationDef, HookDef, CarrierDef, PageDef } from "@i3cm/lib";

export const module = { name: "members", requires: ["base"], version: "0.5.1", minKernel: "0.13.0" };
/**
 * First colour of the module on the colour circle of the tenant's colour scheme; the scheme counts
 * on from there and starts again at 0 after its last number.
 */
export const color = { start: 3 };
/**
 * `members` holds members, memberships, fee classes and departments; below `members/departments`
 * each department gets a room of its own; `members-board` holds the board's documents.
 */
export const rooms: string[] = ["members", "members/departments", "members-board"];
export const profiles: ProfileDef[] = [
  /** Maintains members, memberships, fee classes and departments. Persons of the association live in
   *  the members room; the registrar does not delete persons, only their member part. */
  { name: "registrar", assign: "person", rights: [
    { sign: "+", art: ["read", "write", "create", "delete"], types: ["members:Member", "members:Membership", "members:FeeClass", "members:Department"], room: "members" },
    { sign: "+", art: ["read", "write", "create"], types: ["base:Person"], room: "members" },
    /** Persons outside the members room, e.g. accounts in root, can be linked as department heads. */
    { sign: "+", art: ["read"], types: ["base:Person"], room: "root" } ] },
  /** Reads members, memberships and fee classes, e.g. for a treasurer. */
  { name: "reader", assign: "person", rights: [
    { sign: "+", art: ["read"], types: ["members:Member", "members:Membership", "members:FeeClass", "members:Department", "base:Person"], room: "members" } ] },
  /** The board reads and writes the board documents. Give it to the tenant's group "Board". */
  { name: "board", assign: "person", rights: [
    { sign: "+", art: ["read", "write", "create", "delete"], types: ["members:BoardDocument"], room: "members-board" } ] },
  /**
   * A department head reads their department and the members in it, with their persons. The module
   * assigns this profile to the group of each department at the department's room; its rights have
   * no room of their own and act only there.
   */
  { name: "department-head", assign: "data", rights: [
    { sign: "+", art: ["read"], types: ["members:Department", "members:Member", "base:Person"] } ] },
  /**
   * A member reads the fee classes. The module assigns this profile to its group of all members
   * at the room `members`. A member's own data come from the operation `myMembership`.
   */
  { name: "member", assign: "data", rights: [
    { sign: "+", art: ["read"], types: ["members:FeeClass"] } ] },
  /**
   * Only for the module's account: creates and closes the room and group of each department, keeps
   * the heads and members in their groups, and places objects by the placement rules. It holds
   * every right of `department-head` and `member`, so it may assign them.
   */
  { name: "keeper", assign: "account", rights: [
    { sign: "+", art: ["read"], types: ["members:Department", "members:Member", "members:Membership", "members:FeeClass", "base:Person"], room: "members" },
    { sign: "+", art: ["write"], types: ["members:Department", "members:Member"], room: "members" },
    { sign: "+", art: ["read"], types: ["base:Room", "base:Group", "base:GroupMembership", "base:Assignment", "base:PersonAccount"], room: "members" },
    /* heads may be persons outside the room members; an account is read where the person lives */
    { sign: "+", art: ["read"], types: ["base:Person", "base:PersonAccount"], room: "root" },
    { sign: "+", art: ["create", "delete"], types: ["base:Room"], room: "members" },
    { sign: "+", art: ["grant"], types: ["base:Assignment", "base:Group", "base:GroupMembership"], room: "members" },
    /* a person carries types of other modules too; a right on * places all of them */
    { sign: "+", art: ["place", "remove"], types: ["*"], room: "members" } ] },
  /**
   * Only for the module's second account: reads a member's own data for `myMembership`. It grants
   * nothing, so the data source does not act through an account that may hand out rights.
   */
  { name: "lookup", assign: "account", rights: [
    { sign: "+", art: ["read"], types: ["members:Member", "members:Membership", "members:FeeClass", "members:Department"], room: "members" },
    /* a member's person may lie outside the room members, and the caller usually has no right on
       their own person (base:self acts only in the personal room) */
    { sign: "+", art: ["read"], types: ["base:Person"], room: "root" } ] },
];
/**
 * The module's own accounts. `system` (first: lifecycle hooks and placement rules act as it) keeps
 * rooms, groups and assignments of departments and members; `lookup` only reads, for `myMembership`.
 */
export const carriers: CarrierDef[] = [ { name: "system", profiles: ["keeper"] }, { name: "lookup", profiles: ["lookup"] } ];
/**
 * A department lies in its own room; a member lies in the room of each of its departments. The
 * room `members` is only the fallback: a member who leaves their last department and would lie in
 * no room is put there.
 */
export const placements = [
  { name: "departmentInRoom", type: "members:Department", on: "room",
    action: "place", target: "room" },
  { name: "memberInDepartments", type: "members:Member", on: "departments",
    action: "place", target: "departments.room", fallback: "@members" },
];
export const filters: Record<string, FilterDef> = {
  /** Memberships that have not ended. */
  current: { type: "members:Membership", where: "exitDate.empty() or exitDate >= today()" },
  /** Fee classes in use for new memberships. */
  activeFeeClass: { type: "members:FeeClass", where: "active = true" },
  /** Every department: deleting one leaves the filter, which a hook sees with the old state. */
  anyDepartment: { type: "members:Department", where: "name.exists()" },
};
/**
 * The hook handlers act as `system`, which grants, and cannot be `humanOnly` (a hook runs them, no
 * request). Should an agent a person invited write what triggers them (a department, its heads, a
 * member with an account), the kernel refuses the groups' memberships and assignments in its order,
 * and with them the whole order: such changes are made by the person.
 */
export const operations: OperationDef[] = [
  { name: "departmentRoom", impersonates: ["system"], hookOnly: true },
  { name: "syncHeads", impersonates: ["system"], hookOnly: true },
  { name: "closeDepartment", impersonates: ["system"], hookOnly: true },
  { name: "guardPerson", hookOnly: true },
  { name: "syncMembers", impersonates: ["system"], hookOnly: true },
  { name: "syncAccount", impersonates: ["system"], hookOnly: true },
  /* grants through the carrier: only a person may start it, never an agent a person invited */
  { name: "syncAccounts", impersonates: ["system"], humanOnly: true },
  { name: "myMembership", impersonates: ["lookup"], dataSource: true },
  { name: "upgrade", hookOnly: true },
];
export const hooks: HookDef[] = [
  { type: "members:Department", on: "create", phase: "after", op: "departmentRoom" },
  { type: "members:Department", on: "link", end: "heads", phase: "after", op: "syncHeads" },
  { type: "members:Department", on: "unlink", end: "heads", phase: "after", op: "syncHeads" },
  { filter: "@anyDepartment", on: "leave", op: "closeDepartment" },
  { type: "members:Member", on: "delete", phase: "before", op: "guardPerson" },
  { type: "members:Member", on: "create", phase: "after", op: "syncMembers" },
  { type: "members:Member", on: "delete", phase: "after", op: "syncMembers" },
  { type: "base:PersonAccount", on: "create", phase: "after", op: "syncAccount" },
  { type: "base:PersonAccount", on: "delete", phase: "after", op: "syncAccount" },
  { on: "activate", op: "upgrade" },
  { on: "upgrade", op: "upgrade" },
];
/**
 * Pages beside the tree of views. `my-membership` (own settings: the person menu; the kernel
 * plans a tab of "My settings" for it) shows a member their own data through `myMembership`; `setup` (module
 * administration) shows the fee classes and the departments with their heads for the registrar.
 * Both only read; writing happens in the views, and the server checks every request either page
 * makes. The module has no work page yet.
 */
export const pages: PageDef[] = [
  { name: "my-membership", level: "self", title: "My membership", titleKey: "members-page-my-membership",
    requires: { profiles: ["member"] } },
  { name: "setup", level: "moduleadmin", title: "Fee classes and departments", titleKey: "members-page-setup",
    requires: { profiles: ["registrar"] } },
];
