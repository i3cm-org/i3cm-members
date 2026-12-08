import { aspect } from "@i3cm/lib";

/*
 * `icons` gives the icon of each type a view shows (files under ui/icons/ of the package); an object
 * with several types shows them side by side, ordered by the types' icon weight. The node of each
 * view has an icon of its own as well: ui/icons/view-<view>.svg.
 * TODO: the kernel has no field yet for the icon of a view's node; name it here once it has one.
 */

const memberNode = {
  attributes: { lastName: "lastName", firstName: "firstName", memberNumber: "memberNumber" },
  tabs: {
    memberships: { path: "memberships", columns: { entryDate: "entryDate", exitDate: "exitDate" } },
    departments: { path: "departments", columns: { name: "name" } },
  },
};

/** Departments with their members. */
export const departments = aspect("departments", {
  entry: { type: "members:Department" },
  icons: { "members:Department": "department.svg", "members:Member": "member.svg", "base:Person": "person.svg" },
  nodes: {
    "members:Department": {
      attributes: { name: "name", memberCount: "members.count()" },
      subNodes: { members: { path: "members", folder: true } },
      tabs: { heads: { path: "heads" } },
    },
    "members:Member": memberNode,
  },
});

/** Memberships that have not ended, by year of entry. */
export const memberships = aspect("memberships", {
  entry: { type: "members:Membership", groupBy: ["entryDate.toString().substring(0, 4)"], where: "@current" },
  icons: { "members:Membership": "membership.svg", "members:Member": "member.svg", "members:FeeClass": "fee-class.svg",
    "base:Person": "person.svg" },
  nodes: {
    "members:Membership": {
      attributes: { entryDate: "entryDate", exitDate: "exitDate" },
      tabs: { member: { path: "member" }, feeClass: { path: "feeClass" } },
    },
  },
});

/** Fee classes. */
export const feeClasses = aspect("feeClasses", {
  entry: { type: "members:FeeClass" },
  icons: { "members:FeeClass": "fee-class.svg" },
  nodes: {
    "members:FeeClass": {
      attributes: { name: "name", annualFee: "annualFee", active: "active", membershipCount: "memberships.count()" },
    },
  },
});

/** Board documents, by year of the meeting. */
export const board = aspect("board", {
  entry: { type: "members:BoardDocument", groupBy: ["meetingDate.toString().substring(0, 4)"] },
  icons: { "members:BoardDocument": "board-document.svg" },
  nodes: {
    "members:BoardDocument": {
      attributes: { title: "title", meetingDate: "meetingDate", kind: "kind" },
      files: { "{_content.filename}": "_content" },
    },
  },
});
