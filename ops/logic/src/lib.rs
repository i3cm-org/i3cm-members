//! Operations and hooks of the members module, written against a small `Host` trait so that they
//! can be tested without the kernel. The component (`members-ops`) implements `Host` on the
//! kernel's connection.
//!
//! Each department has a room below `members/departments`, a group named
//! `members:department:<id of the department>` in that room, and an assignment of the profile
//! `members:department-head` to the group at the room. The heads of the department are the members
//! of the group. The group `members:members` in the room `members` holds every person who is a
//! member and has an account; it holds the profile `members:member` at the room `members`.
//!
//! Every hook brings this structure to its target state and writes only what differs, so a second
//! run writes nothing and the order of the hooks within one order does not matter.

pub mod departments;
pub mod members;
pub mod own;
pub mod structure;

use serde_json::{Map, Value, json};

pub const DEPARTMENT: &str = "members:Department";
pub const MEMBER: &str = "members:Member";
pub const MEMBERSHIP: &str = "members:Membership";
pub const FEE_CLASS: &str = "members:FeeClass";
pub const PERSON: &str = "base:Person";
pub const ACCOUNT: &str = "base:PersonAccount";
pub const ROOM: &str = "base:Room";
pub const GROUP: &str = "base:Group";
pub const GROUP_MEMBERSHIP: &str = "base:GroupMembership";
pub const ASSIGNMENT: &str = "base:Assignment";

/// The module's room for members, memberships, fee classes and departments.
pub const MEMBERS_ROOM: &str = "members";
/// The module's room below which each department gets a room of its own.
pub const DEPARTMENTS_ROOM: &str = "members/departments";
/// The group of all members with an account.
pub const MEMBERS_GROUP: &str = "members:members";
/// The profile the module assigns to the group of each department.
pub const HEAD_PROFILE: &str = "members:department-head";
/// The profile the module assigns to the group of all members.
pub const MEMBER_PROFILE: &str = "members:member";

/// The name of the group of a department.
pub fn department_group(department: &str) -> String {
    format!("members:department:{department}")
}

/// What the code needs from the kernel. Every call is checked against the rights of the handle's
/// identity.
pub trait Host {
    /// The account (identity) the handle acts as; for a person, the person object.
    fn me(&self) -> String;
    /// One object as the kernel's object view: `rooms`, `parts` with attributes per type,
    /// `references` (`{end: [id, …]}`, at most 100 per end), `referencesTruncated`, `_version`.
    fn get(&self, id: &str) -> Result<Value, String>;
    /// IDs at a reference end, from `offset`, at most `limit`.
    fn ends(&self, id: &str, end: &str, offset: u32, limit: u32) -> Result<Vec<String>, String>;
    /// Apply operations in the open order; answers `{local name: id}`.
    fn order(&self, ops: &Value) -> Result<Value, String>;
    /// What stands in the way of deleting `ids`, as `object.referenced` would name it:
    /// `{"blockers": [{"object", "type", "field", "target"}], "total", "more_hidden"}`, at most 100.
    /// In a delete hook, with the id of the deleted object: what still refers to it.
    fn blockers(&self, ids: &[&str]) -> Result<Value, String>;
    /// May the identity do `art` on the object now? `create@ns:Type` on a room: may an object of
    /// the type be created in it, also when the identity cannot read the room (kernel interface
    /// 0.10 or later; built against an earlier one, the answer is `false` for such a room).
    fn may(&self, id: &str, art: &str) -> Result<bool, String>;
    /// `{"where"?, "after"?, "limit"?}` answers `{"items": [...], "next": id | null}`;
    /// `{"equals": {…}}` answers an array.
    fn query(&self, t: &str, filter: &Value) -> Result<Value, String>;
    /// The rooms of this module as `{name: id}`.
    fn rooms(&self) -> Result<Value, String>;
    /// A handle on the open order acting as the module's carrier `system` (profile `keeper`).
    fn system(&self) -> Result<Box<dyn Host + '_>, String>;
    /// A handle on the open order acting as the module's carrier `lookup` (profile `lookup`),
    /// which only reads and grants nothing.
    fn lookup(&self) -> Result<Box<dyn Host + '_>, String>;
}

/// A module error as the kernel expects it.
pub fn error(id: &str, status: u16, description: &str, hint: &str, params: Value) -> String {
    json!({ "error_id": id, "status": status, "description": description, "hint": hint, "params": params }).to_string()
}

pub(crate) fn part<'a>(view: &'a Value, t: &str) -> Option<&'a Map<String, Value>> {
    view["parts"].as_array()?.iter().find(|p| p["type"] == t)?["attributes"].as_object()
}

pub(crate) fn first_end(view: &Value, end: &str) -> Option<String> {
    view["references"][end]
        .as_array()?
        .first()?
        .as_str()
        .map(String::from)
}

pub(crate) fn all_ends(host: &dyn Host, id: &str, end: &str) -> Result<Vec<String>, String> {
    let mut out = vec![];
    loop {
        let page = host.ends(id, end, out.len() as u32, 500)?;
        let n = page.len();
        out.extend(page);
        if n < 500 {
            return Ok(out);
        }
    }
}

/// The ids at an end of an object already read, all of them also when the view was truncated.
pub(crate) fn end_of(
    host: &dyn Host,
    view: &Value,
    id: &str,
    end: &str,
) -> Result<Vec<String>, String> {
    let truncated = view["referencesTruncated"]
        .as_array()
        .is_some_and(|a| a.iter().any(|e| e == end));
    if truncated {
        return all_ends(host, id, end);
    }
    Ok(view["references"][end]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default())
}

pub(crate) fn param<'a>(params: &'a Value, key: &str) -> Option<&'a str> {
    params[key].as_str().filter(|s| !s.is_empty())
}

/// Operations without parameters accept only none (null) or an empty object and refuse anything
/// else, also a string, number, boolean or array: `members.no_parameters`.
pub(crate) fn no_parameters(params: &Value, hint: &str) -> Result<(), String> {
    let none = params.is_null() || params.as_object().is_some_and(|p| p.is_empty());
    if !none {
        return Err(error(
            "members.no_parameters",
            400,
            "the operation takes no parameters",
            hint,
            json!({}),
        ));
    }
    Ok(())
}

pub(crate) fn text(attrs: &Map<String, Value>, key: &str) -> Value {
    attrs.get(key).cloned().unwrap_or(Value::Null)
}

/// Hook handlers run only as hooks: the kernel refuses other callers (`hookOnly`), and the handler
/// refuses parameters without the event.
pub(crate) fn hook_event<'a>(params: &'a Value, op: &str) -> Result<&'a str, String> {
    param(params, "on").ok_or_else(|| {
        error(
            "members.hook_only",
            400,
            "this operation runs only as a hook of the module",
            "Nothing to call: the module runs it by itself.",
            json!({ "op": op }),
        )
    })
}

pub(crate) fn hook_id<'a>(params: &'a Value, op: &str) -> Result<&'a str, String> {
    hook_event(params, op)?;
    param(params, "id").ok_or_else(|| {
        error(
            "members.missing_id",
            400,
            "the hook was called without the object's id",
            "Nothing to call: the module runs it by itself.",
            json!({ "op": op }),
        )
    })
}

#[cfg(test)]
mod tests;
