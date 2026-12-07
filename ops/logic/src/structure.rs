//! Rooms, groups, group memberships and assignments: finding them and bringing them to a target
//! state. What is missing is collected in a [`Plan`] and written in one call of `order`, so that a
//! room and the end that points to it are created in the same order.

use crate::*;

/// What a hook changed in the groups, as person ids.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Outcome {
    /// Persons who became members of a group.
    pub added: Vec<String>,
    /// Persons whose membership in a group ended.
    pub removed: Vec<String>,
    /// Persons who belong into a group but have no account, so they cannot be members of one.
    pub without_account: Vec<String>,
}

impl Outcome {
    pub fn to_json(&self) -> Value {
        let mut without = self.without_account.clone();
        without.sort();
        without.dedup();
        json!({ "added": self.added, "removed": self.removed, "withoutAccount": without })
    }
}

/// Operations to write, with local names for the objects they create.
#[derive(Default)]
pub struct Plan {
    ops: Vec<Value>,
    refs: usize,
    pub outcome: Outcome,
}

impl Plan {
    fn fresh(&mut self, kind: &str) -> String {
        self.refs += 1;
        format!("{kind}{}", self.refs)
    }

    /// Create an object of type `t` in `room` (an id, a local name or a room of the module).
    fn create(&mut self, kind: &str, room: &str, t: &str, attrs: Value) -> String {
        let r = self.fresh(kind);
        self.ops
            .push(json!({ "op": "create", "ref": r, "room": room, "types": { t: attrs } }));
        r
    }

    fn link(&mut self, reference: &str, from: &str, to: &str) {
        self.ops
            .push(json!({ "op": "link", "reference": reference, "from": from, "to": to }));
    }

    fn delete(&mut self, id: &str) {
        self.ops.push(json!({ "op": "delete", "id": id }));
    }

    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }

    /// Write what is planned in one call; nothing when nothing differs.
    pub fn run(self, host: &dyn Host) -> Result<Outcome, String> {
        if !self.ops.is_empty() {
            host.order(&Value::Array(self.ops))?;
        }
        Ok(self.outcome)
    }
}

/// The id of a room of the module.
pub fn room_id(host: &dyn Host, name: &str) -> Result<String, String> {
    let rooms = host.rooms()?;
    rooms[name].as_str().map(String::from).ok_or_else(|| {
        error(
            "members.room_missing",
            409,
            "a room of the module is missing in the tenant",
            "Sync the module again; the kernel creates the rooms of the module.",
            json!({ "room": name }),
        )
    })
}

fn ids_of(answer: &Value) -> Vec<String> {
    let list = answer
        .as_array()
        .or_else(|| answer["items"].as_array())
        .cloned()
        .unwrap_or_default();
    list.iter()
        .filter_map(|x| x["id"].as_str().map(String::from))
        .collect()
}

/// A group by its name; names of groups are unique in a tenant.
pub fn find_group(host: &dyn Host, name: &str) -> Result<Option<String>, String> {
    let found = host.query(GROUP, &json!({ "equals": { "name": name } }))?;
    Ok(ids_of(&found).into_iter().next())
}

/// The profile object of a profile of the module, by its name (`members:<name>`).
pub fn find_profile(host: &dyn Host, name: &str) -> Result<String, String> {
    let found = host.query(PROFILE, &json!({ "equals": { "name": name } }))?;
    ids_of(&found).into_iter().next().ok_or_else(|| {
        error(
            "members.profile_missing",
            409,
            "a profile of the module is missing in the tenant",
            "Sync the module again; the kernel creates the profiles of the module.",
            json!({ "profile": name }),
        )
    })
}

/// All ids of objects of a type, paged.
pub fn all_of(host: &dyn Host, t: &str) -> Result<Vec<String>, String> {
    let mut out = vec![];
    let mut after: Option<String> = None;
    loop {
        let mut filter = json!({ "limit": 500 });
        if let Some(a) = &after {
            filter["after"] = json!(a);
        }
        let page = host.query(t, &filter)?;
        out.extend(ids_of(&page));
        match page["next"].as_str() {
            Some(n) if !n.is_empty() => after = Some(n.to_string()),
            _ => return Ok(out),
        }
    }
}

/// The memberships of a group as `(membership, member)`.
pub fn group_members(host: &dyn Host, group: &str) -> Result<Vec<(String, String)>, String> {
    let view = host.get(group)?;
    let mut out = vec![];
    for m in end_of(host, &view, group, "memberships")? {
        let Ok(mview) = host.get(&m) else {
            continue;
        };
        if let Some(member) = first_end(&mview, "member") {
            out.push((m, member));
        }
    }
    Ok(out)
}

/// Does the group hold an assignment of the profile?
fn has_assignment(host: &dyn Host, group: &str, profile: &str) -> Result<bool, String> {
    let view = host.get(group)?;
    for a in end_of(host, &view, group, "assignments")? {
        if let Ok(aview) = host.get(&a)
            && end_of(host, &aview, &a, "profile")?
                .iter()
                .any(|p| p == profile)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The first room an object lies in.
fn room_of(view: &Value) -> Option<String> {
    view["rooms"]
        .as_array()
        .and_then(|r| r.first())
        .and_then(Value::as_str)
        .or_else(|| view["room"].as_str())
        .map(String::from)
}

/// A group of the module with its room and its current memberships.
pub struct GroupState {
    /// The group's id, or the local name of a group planned in this order.
    pub group: String,
    /// The room of the group (id or local name).
    pub room: String,
    /// `(membership, member)`; empty for a new group.
    pub members: Vec<(String, String)>,
}

/// Make sure a group named `name` exists in `room`, assigned `profile` at that room with
/// `profileRooms = false`.
fn ensure_group(
    host: &dyn Host,
    plan: &mut Plan,
    name: &str,
    room: &str,
    profile: &str,
) -> Result<GroupState, String> {
    match find_group(host, name)? {
        Some(group) => {
            let gview = host.get(&group)?;
            let room = room_of(&gview).unwrap_or_else(|| room.to_string());
            let profile_id = find_profile(host, profile)?;
            if !has_assignment(host, &group, &profile_id)? {
                assign(plan, &room, &group, &profile_id);
            }
            let members = group_members(host, &group)?;
            Ok(GroupState {
                group,
                room,
                members,
            })
        }
        None => {
            let profile_id = find_profile(host, profile)?;
            let group = plan.create("group", room, GROUP, json!({ "name": name }));
            assign(plan, room, &group, &profile_id);
            Ok(GroupState {
                group,
                room: room.to_string(),
                members: vec![],
            })
        }
    }
}

fn assign(plan: &mut Plan, room: &str, group: &str, profile: &str) {
    let a = plan.create(
        "assignment",
        room,
        ASSIGNMENT,
        json!({ "profileRooms": false }),
    );
    plan.link("base:Assignment.holder", &a, group);
    plan.link("base:Assignment.profile", &a, profile);
}

/// The group of all members, created with its assignment when missing.
pub fn ensure_members_group(host: &dyn Host, plan: &mut Plan) -> Result<GroupState, String> {
    let room = room_id(host, MEMBERS_ROOM)?;
    ensure_group(host, plan, MEMBERS_GROUP, &room, MEMBER_PROFILE)
}

/// The room, group and assignment of a department, created when missing. The room is linked to
/// the department in the same order. `None` when the object is no department (any more).
pub fn ensure_department(
    host: &dyn Host,
    plan: &mut Plan,
    department: &str,
) -> Result<Option<(Value, GroupState)>, String> {
    let Ok(view) = host.get(department) else {
        return Ok(None);
    };
    let Some(d) = part(&view, DEPARTMENT) else {
        return Ok(None);
    };
    let room = match first_end(&view, "room") {
        Some(room) => room,
        None => {
            let parent = room_id(host, DEPARTMENTS_ROOM)?;
            let name = d.get("name").cloned().unwrap_or(Value::Null);
            let room = plan.create("room", &parent, ROOM, json!({ "name": name }));
            plan.link("members:Department.room", department, &room);
            room
        }
    };
    let state = ensure_group(
        host,
        plan,
        &department_group(department),
        &room,
        HEAD_PROFILE,
    )?;
    Ok(Some((view, state)))
}

/// Split persons into those with an account and those without. Persons the identity cannot read
/// are left out.
pub fn with_account(host: &dyn Host, persons: &[String]) -> (Vec<String>, Vec<String>) {
    let mut with = vec![];
    let mut without = vec![];
    for p in persons {
        if with.contains(p) || without.contains(p) {
            continue;
        }
        let Ok(view) = host.get(p) else {
            continue;
        };
        if part(&view, ACCOUNT).is_some() {
            with.push(p.clone());
        } else {
            without.push(p.clone());
        }
    }
    (with, without)
}

/// Bring memberships of a group to the target: every person in `desired` is a member exactly once;
/// of the memberships in `current`, those of other persons and duplicates end. Only the memberships
/// passed in `current` are looked at.
pub fn sync_group(
    plan: &mut Plan,
    state: &GroupState,
    current: &[(String, String)],
    desired: &[String],
) {
    let mut kept: Vec<&str> = vec![];
    for (membership, member) in current {
        if desired.contains(member) && !kept.contains(&member.as_str()) {
            kept.push(member);
        } else {
            plan.delete(membership);
            if !desired.contains(member) {
                plan.outcome.removed.push(member.clone());
            }
        }
    }
    for person in desired {
        if kept.contains(&person.as_str()) {
            continue;
        }
        kept.push(person);
        let m = plan.create("membership", &state.room, GROUP_MEMBERSHIP, json!({}));
        plan.link("base:GroupMembership.group", &m, &state.group);
        plan.link("base:GroupMembership.member", &m, person);
        plan.outcome.added.push(person.clone());
    }
}

/// The department's group to its heads: heads with an account are members, nobody else.
pub fn sync_department(host: &dyn Host, plan: &mut Plan, department: &str) -> Result<(), String> {
    let Some((view, state)) = ensure_department(host, plan, department)? else {
        return Ok(());
    };
    let heads = end_of(host, &view, department, "heads")?;
    let (with, without) = with_account(host, &heads);
    plan.outcome.without_account.extend(without);
    let current = state.members.clone();
    sync_group(plan, &state, &current, &with);
    Ok(())
}
