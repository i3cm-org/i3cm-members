import { aspect } from "@i3cm/lib";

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
  nodes: {
    "members:FeeClass": {
      attributes: { name: "name", annualFee: "annualFee", active: "active", membershipCount: "memberships.count()" },
    },
  },
});

/** Board documents, by year of the meeting. */
export const board = aspect("board", {
  entry: { type: "members:BoardDocument", groupBy: ["meetingDate.toString().substring(0, 4)"] },
  nodes: {
    "members:BoardDocument": {
      attributes: { title: "title", meetingDate: "meetingDate", kind: "kind" },
      files: { "{_content.filename}": "_content" },
    },
  },
});
