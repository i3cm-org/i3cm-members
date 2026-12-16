import { aspect } from "@i3cm/lib";

/*
 * `icons` gives the icon of each type a view shows (files under ui/icons/ of the package), also for
 * types of other modules; inside the view it replaces the icon of the type's default view. An
 * object with several types shows their icons side by side, ordered by the types' icon weight.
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
