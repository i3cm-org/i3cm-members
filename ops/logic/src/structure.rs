//! Rooms, groups, group memberships and assignments: finding them and bringing them to a target
//! state. What is missing is collected in a [`Plan`] and written in one call of `order`, so that a
//! room and the end that points to it are created in the same order.

use crate::*;

/// A link object and the object at its far end, e.g. `(membership, member)`.
pub type Pair = (String, String);

/// What a hook changed in the groups, as person ids.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Outcome {
    /// Persons who became members of a group.
    pub added: Vec<String>,
    /// Persons whose membership in a group ended.
    pub removed: Vec<String>,
    /// Persons who belong into a group but have no account, so they cannot be members of one.
    pub without_account: Vec<String>,
    /// Group memberships whose member the module's account cannot read; they are kept.
    pub unreadable: Vec<String>,
}

fn push_once(list: &mut Vec<String>, id: &str) {
    if !list.iter().any(|x| x == id) {
        list.push(id.to_string());
    }
}

impl Outcome {
    pub fn without(&mut self, person: &str) {
        push_once(&mut self.without_account, person);
    }

    pub fn unreadable(&mut self, person: &str) {
        push_once(&mut self.unreadable, person);
    }

    pub fn to_json(&self) -> Value {
        json!({ "added": self.added, "removed": self.removed,
                "withoutAccount": self.without_account, "unreadable": self.unreadable })
    }
}

/// Operations to write, with local names for the objects they create.
#[derive(Default)]
pub struct Plan {
    ops: Vec<Value>,
    pub outcome: Outcome,
}

/// The local name of an object a hook creates, from what the object is (`kind`) and what makes it
/// unique (`key`: the department of a room, the name of a group, the group and person of a
/// membership, the group and profile of an assignment).
///
/// The kernel keeps one set of local names for a whole order, the orders of its hooks included, so
/// a hook that runs twice in one order (two departments created in one order, or a department and
/// its heads) must not reuse a name. A name made from ids differs between the objects of one order.
///
/// Limit: an object created, deleted and created again in one order gets the same name twice, for
/// example a head linked, unlinked and linked again; the kernel then refuses the order with
/// `order.duplicate_ref`. Once the kernel keeps local names per call of `order`, a counter per plan
/// is enough again and the limit goes.
fn local_name(kind: &str, key: &str) -> String {
    format!("{kind}:{key}")
}

impl Plan {
    /// Create an object of type `t` in `room` (an id, a local name or a room of the module); `key`
    /// makes its local name unique within the order (see [`local_name`]).
    fn create(&mut self, kind: &str, key: &str, room: &str, t: &str, attrs: Value) -> String {
        let r = local_name(kind, key);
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

/// Takes a deleted member or department `id` out of `members:Member.departments` of the others, so
/// that they do not stand in the way of the delete: 100 links per call, as many as the kernel names.
/// Links of other open transactions are not ours to end; the kernel then refuses the delete.
pub fn release(host: &dyn Host, id: &str) -> Result<(), String> {
    let mut last = u64::MAX;
    loop {
        let left = host.blockers(&[id])?;
        // every round ends links; without progress the kernel names what is left
        let total = left["total"].as_u64().unwrap_or(0);
        if total >= last {
            return Ok(());
        }
        last = total;
        let ops: Vec<Value> = left["blockers"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|b| {
                b["target"] == id
                    && b["transaction"].is_null()
                    && ((b["type"] == MEMBER && b["field"] == "departments")
                        || (b["type"] == DEPARTMENT && b["field"] == "members"))
            })
            .map(|b| json!({ "op": "unlink", "id": b["object"], "end": b["field"], "target": id }))
            .collect();
        if ops.is_empty() {
            return Ok(());
        }
        host.order(&Value::Array(ops))?;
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

/// Is this the kernel's answer for an object the identity cannot read (or that is gone)?
pub fn is_not_found(e: &str) -> bool {
    serde_json::from_str::<Value>(e).is_ok_and(|v| v["error_id"] == "object.not_found")
}

/// The memberships of a group as `(membership, member)`. A membership that is gone is skipped;
/// other errors are passed on.
pub fn group_members(host: &dyn Host, group: &str) -> Result<Vec<(String, String)>, String> {
    Ok(group_memberships(host, group)?.0)
}

/// The memberships of a group as `(membership, member)`, and apart the memberships whose member
/// the identity cannot read (the kernel shows only readable targets at an end).
pub fn group_memberships(host: &dyn Host, group: &str) -> Result<(Vec<Pair>, Vec<String>), String> {
    let view = host.get(group)?;
    let mut out = vec![];
    let mut hidden = vec![];
    for m in end_of(host, &view, group, "memberships")? {
        let mview = match host.get(&m) {
            Ok(v) => v,
            Err(e) if is_not_found(&e) => continue,
            Err(e) => return Err(e),
        };
        match first_end(&mview, "member") {
            Some(member) => out.push((m, member)),
            None => hidden.push(m),
        }
    }
    Ok((out, hidden))
}

/// The memberships of one person, read from the person's own end `groupMemberships`, as
/// `(membership, group)`. Cheaper than reading every membership of a large group.
pub fn person_memberships(
    host: &dyn Host,
    view: &Value,
    person: &str,
) -> Result<Vec<(String, String)>, String> {
    let mut out = vec![];
    for m in end_of(host, view, person, "groupMemberships")? {
        let mview = match host.get(&m) {
            Ok(v) => v,
            Err(e) if is_not_found(&e) => continue,
            Err(e) => return Err(e),
        };
        if let Some(group) = first_end(&mview, "group") {
            out.push((m, group));
        }
    }
    Ok(out)
}

/// The memberships of one person in one group, read from the group, as `(membership, group)`. For a
/// person who just lost the account: the end `groupMemberships` belongs to the account, but the
/// links are still there, and the kernel refuses the order (`reference.type_lost`) while they are.
/// Reads every membership of the group.
pub fn memberships_in(
    host: &dyn Host,
    state: &GroupState,
    person: &str,
) -> Result<Vec<Pair>, String> {
    if state.new {
        return Ok(vec![]);
    }
    Ok(group_members(host, &state.group)?
        .into_iter()
        .filter(|(_, member)| member == person)
        .map(|(m, _)| (m, state.group.clone()))
        .collect())
}

/// Does the group hold an assignment of the profile (`members:<name>`) without `profileRooms`?
/// The kernel keeps the profile as a name on the assignment.
fn has_assignment(host: &dyn Host, group: &str, profile: &str) -> Result<bool, String> {
    let view = host.get(group)?;
    for a in end_of(host, &view, group, "assignments")? {
        let aview = match host.get(&a) {
            Ok(v) => v,
            Err(e) if is_not_found(&e) => continue,
            Err(e) => return Err(e),
        };
        if let Some(attrs) = part(&aview, ASSIGNMENT)
            && attrs.get("profile").and_then(Value::as_str) == Some(profile)
            && attrs.get("profileRooms").and_then(Value::as_bool) != Some(true)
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

/// A group of the module with its room.
pub struct GroupState {
    /// The group's id, or the local name of a group planned in this order.
    pub group: String,
    /// The room of the group (id or local name).
    pub room: String,
    /// The group is planned in this order: it has no memberships yet.
    pub new: bool,
}

impl GroupState {
    /// All memberships of the group as `(membership, member)`; none for a new group. Memberships
    /// whose member the identity cannot read are kept and reported as `unreadable`.
    pub fn members(
        &self,
        host: &dyn Host,
        plan: &mut Plan,
    ) -> Result<Vec<(String, String)>, String> {
        if self.new {
            return Ok(vec![]);
        }
        let (members, hidden) = group_memberships(host, &self.group)?;
        for m in hidden {
            plan.outcome.unreadable(&m);
        }
        Ok(members)
    }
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
            if !has_assignment(host, &group, profile)? {
                assign(plan, &room, &group, profile);
            }
            Ok(GroupState {
                group,
                room,
                new: false,
            })
        }
        None => {
            let group = plan.create("group", name, room, GROUP, json!({ "name": name }));
            assign(plan, room, &group, profile);
            Ok(GroupState {
                group,
                room: room.to_string(),
                new: true,
            })
        }
    }
}

/// Assign `profile` (`members:<name>`) to `group` at `room`, its rights acting only there.
fn assign(plan: &mut Plan, room: &str, group: &str, profile: &str) {
    let a = plan.create(
        "assignment",
        &format!("{group}:{profile}"),
        room,
        ASSIGNMENT,
        json!({ "profile": profile, "profileRooms": false }),
    );
    plan.link("base:Assignment.holder", &a, group);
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
    let view = match host.get(department) {
        Ok(v) => v,
        Err(e) if is_not_found(&e) => return Ok(None),
        Err(e) => return Err(e),
    };
    let Some(d) = part(&view, DEPARTMENT) else {
        return Ok(None);
    };
    let room = match first_end(&view, "room") {
        Some(room) => room,
        None => {
            let parent = room_id(host, DEPARTMENTS_ROOM)?;
            let name = d.get("name").cloned().unwrap_or(Value::Null);
            let room = plan.create("room", department, &parent, ROOM, json!({ "name": name }));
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

/// Split persons into those with an account and those without; persons the identity cannot read
/// go to `plan.outcome.unreadable`.
pub fn with_account(
    host: &dyn Host,
    plan: &mut Plan,
    persons: &[String],
) -> Result<Vec<String>, String> {
    let mut with: Vec<String> = vec![];
    for p in persons {
        if with.contains(p) {
            continue;
        }
        let view = match host.get(p) {
            Ok(v) => v,
            Err(e) if is_not_found(&e) => {
                plan.outcome.unreadable(p);
                continue;
            }
            Err(e) => return Err(e),
        };
        if part(&view, ACCOUNT).is_some() {
            with.push(p.clone());
        } else {
            plan.outcome.without(p);
        }
    }
    Ok(with)
}

/// Bring memberships of a group to the target: every person in `desired` is a member exactly once;
/// of the memberships in `current`, duplicates end, and so do those of other persons, unless the
/// module's account cannot read the person: such a membership is kept and the person reported.
/// Only the memberships passed in `current` are looked at.
pub fn sync_group(
    host: &dyn Host,
    plan: &mut Plan,
    state: &GroupState,
    current: &[(String, String)],
    desired: &[String],
) -> Result<(), String> {
    let mut kept: Vec<&str> = vec![];
    for (membership, member) in current {
        if kept.contains(&member.as_str()) {
            plan.delete(membership);
            continue;
        }
        if desired.contains(member) {
            kept.push(member);
            continue;
        }
        match host.get(member) {
            Err(e) if is_not_found(&e) => {
                plan.outcome.unreadable(membership);
                kept.push(member);
            }
            Err(e) => return Err(e),
            Ok(_) => {
                plan.delete(membership);
                plan.outcome.removed.push(member.clone());
            }
        }
    }
    for person in desired {
        if kept.contains(&person.as_str()) {
            continue;
        }
        kept.push(person);
        let m = plan.create(
            "membership",
            &format!("{}:{person}", state.group),
            &state.room,
            GROUP_MEMBERSHIP,
            json!({}),
        );
        plan.link("base:GroupMembership.group", &m, &state.group);
        plan.link("base:GroupMembership.member", &m, person);
        plan.outcome.added.push(person.clone());
    }
    Ok(())
}

/// The department's group to its heads: heads with an account are members, nobody else.
pub fn sync_department(host: &dyn Host, plan: &mut Plan, department: &str) -> Result<(), String> {
    let Some((view, state)) = ensure_department(host, plan, department)? else {
        return Ok(());
    };
    let heads = end_of(host, &view, department, "heads")?;
    let with = with_account(host, plan, &heads)?;
    let current = state.members(host, plan)?;
    sync_group(host, plan, &state, &current, &with)
}

/// One person in one group of the module, read from the person's own memberships: a member
/// exactly once when `wanted`, else not at all.
pub fn sync_person(
    host: &dyn Host,
    plan: &mut Plan,
    state: &GroupState,
    own: &[(String, String)],
    person: &str,
    wanted: bool,
) -> Result<(), String> {
    let current: Vec<(String, String)> = own
        .iter()
        .filter(|(_, g)| !state.new && *g == state.group)
        .map(|(m, _)| (m.clone(), person.to_string()))
        .collect();
    let desired = if wanted {
        vec![person.to_string()]
    } else {
        vec![]
    };
    sync_group(host, plan, state, &current, &desired)
}
