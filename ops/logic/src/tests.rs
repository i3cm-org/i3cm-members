//! Tests against a small kernel in memory: it keeps objects with parts, references and rooms and
//! applies the orders the code writes, so a second run can show that nothing is written again.

use super::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

mod departments;
mod members;
mod own;

#[derive(Clone, Default)]
struct Obj {
    types: BTreeMap<String, Value>,
    refs: BTreeMap<String, Vec<String>>,
    rooms: Vec<String>,
}

#[derive(Default)]
struct World {
    objs: BTreeMap<String, Obj>,
    next: usize,
    /// Objects nobody reads, not even the carrier.
    hidden: Vec<String>,
    /// Every call of `order`, from any handle.
    orders: Vec<Value>,
    /// Links still held by others to a deleted object, as `blockers` names them.
    left: Vec<Value>,
    /// The local names used so far in the open order.
    order_names: BTreeSet<String>,
    /// Several calls of `order` belong to one order (see [`Fake::in_one_order`]); otherwise each
    /// call is an order of its own.
    one_order: bool,
}

/// The kernel as the caller sees it; `Sys` is the same kernel as the carrier.
struct Fake {
    w: RefCell<World>,
    me: String,
    /// May the caller create departments in the room `members`?
    caller_may: bool,
    /// The rooms the caller reads; none by default, as the registrar.
    caller_reads: Vec<String>,
    /// Every question asked through `may` by the caller, as `(id, art)`.
    asked: RefCell<Vec<(String, String)>>,
    /// Every id read with `get`, from any handle.
    reads: RefCell<Vec<String>>,
    /// The carriers the code acted as, in order.
    carriers: RefCell<Vec<String>>,
}

struct Sys<'a>(&'a Fake);

/// Both ends of a reference: the declaring end and the end at the target.
fn ends_of(reference: &str) -> (&'static str, &'static str) {
    match reference {
        "members:Department.room" => ("room", "department"),
        "members:Department.heads" => ("heads", "headOfDepartments"),
        "members:Member.departments" => ("departments", "members"),
        "members:Membership.member" => ("member", "memberships"),
        "members:Membership.feeClass" => ("feeClass", "memberships"),
        "base:Room.parent" => ("parent", "children"),
        "base:GroupMembership.group" => ("group", "memberships"),
        "base:GroupMembership.member" => ("member", "groupMemberships"),
        "base:Assignment.holder" => ("holder", "assignments"),
        other => panic!("unknown reference {other}"),
    }
}

fn not_found() -> String {
    error("object.not_found", 404, "not found", "", json!({}))
}

impl World {
    fn has(&self, id: &str, t: &str) -> bool {
        self.objs.get(id).is_some_and(|o| o.types.contains_key(t))
    }

    fn of_type(&self, t: &str) -> Vec<String> {
        self.objs
            .iter()
            .filter(|(id, o)| o.types.contains_key(t) && !self.hidden.contains(id))
            .map(|(id, _)| id.clone())
            .collect()
    }

    fn put(&mut self, id: &str, room: &str, types: Value) {
        let types = types
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        self.objs.insert(
            id.into(),
            Obj {
                types,
                refs: BTreeMap::new(),
                rooms: vec![room.into()],
            },
        );
    }

    fn link(&mut self, reference: &str, from: &str, to: &str) {
        let (a, b) = ends_of(reference);
        self.objs
            .get_mut(from)
            .expect("link from")
            .refs
            .entry(a.into())
            .or_default()
            .push(to.into());
        self.objs
            .get_mut(to)
            .expect("link to")
            .refs
            .entry(b.into())
            .or_default()
            .push(from.into());
    }

    fn unlink(&mut self, reference: &str, from: &str, to: &str) {
        let (a, b) = ends_of(reference);
        if let Some(v) = self.objs.get_mut(from).unwrap().refs.get_mut(a) {
            v.retain(|x| x != to);
        }
        if let Some(v) = self.objs.get_mut(to).unwrap().refs.get_mut(b) {
            v.retain(|x| x != from);
        }
    }

    /// Delete as the kernel does: links end, a group takes its memberships and assignments
    /// along, a room refuses while an object lies only there.
    fn delete(&mut self, id: &str) -> Result<(), String> {
        let Some(obj) = self.objs.get(id).cloned() else {
            return Err(not_found());
        };
        if obj.types.contains_key(ROOM) {
            let alone = self
                .objs
                .iter()
                .any(|(oid, o)| oid != id && o.rooms.len() == 1 && o.rooms[0] == id);
            if alone {
                return Err(error(
                    "room.not_empty",
                    409,
                    "room not empty",
                    "",
                    json!({}),
                ));
            }
            for o in self.objs.values_mut() {
                o.rooms.retain(|r| r != id);
            }
        }
        if obj.types.contains_key(GROUP) {
            for end in ["memberships", "assignments"] {
                for m in obj.refs.get(end).cloned().unwrap_or_default() {
                    self.delete(&m)?;
                }
            }
        }
        self.objs.remove(id);
        for o in self.objs.values_mut() {
            for v in o.refs.values_mut() {
                v.retain(|x| x != id);
            }
        }
        Ok(())
    }

    fn apply(&mut self, ops: &Value) -> Result<Value, String> {
        self.orders.push(ops.clone());
        // as the kernel: a local name is used once in an order, the orders of its hooks included
        if !self.one_order {
            self.order_names.clear();
        }
        for op in ops.as_array().expect("ops as array") {
            if let Some(r) = op["ref"].as_str()
                && !self.order_names.insert(r.to_string())
            {
                return Err(error(
                    "order.duplicate_ref",
                    400,
                    "local reference used twice",
                    "",
                    json!({ "ref": r }),
                ));
            }
        }
        let mut local: BTreeMap<String, String> = BTreeMap::new();
        let resolve = |local: &BTreeMap<String, String>, s: &str| -> String {
            local.get(s).cloned().unwrap_or_else(|| s.to_string())
        };
        for op in ops.as_array().expect("ops as array") {
            match op["op"].as_str().unwrap() {
                "create" => {
                    self.next += 1;
                    let id = format!("n{}", self.next);
                    let room = resolve(&local, op["room"].as_str().unwrap());
                    assert!(
                        self.objs.contains_key(&room),
                        "create in unknown room {room}"
                    );
                    self.put(&id, &room, op["types"].clone());
                    if op["types"].get(ROOM).is_some() {
                        self.link("base:Room.parent", &id, &room);
                    }
                    local.insert(op["ref"].as_str().unwrap().into(), id);
                }
                "link" => {
                    let from = resolve(&local, op["from"].as_str().unwrap());
                    let to = resolve(&local, op["to"].as_str().unwrap());
                    self.link(op["reference"].as_str().unwrap(), &from, &to);
                }
                "delete" => {
                    let id = resolve(&local, op["id"].as_str().unwrap());
                    self.delete(&id)?;
                }
                "unlink" => {
                    let (object, end, target) = (&op["id"], &op["end"], &op["target"]);
                    self.left.retain(|b| {
                        b["object"] != *object || b["field"] != *end || b["target"] != *target
                    });
                }
                other => panic!("unexpected op {other}"),
            }
        }
        Ok(json!(local))
    }

    fn view(&self, id: &str) -> Result<Value, String> {
        if self.hidden.iter().any(|h| h == id) {
            return Err(not_found());
        }
        let o = self.objs.get(id).ok_or_else(not_found)?;
        let parts: Vec<Value> = o
            .types
            .iter()
            .map(|(t, a)| json!({ "type": t, "attributes": a }))
            .collect();
        // as the kernel: only readable targets at the ends, and the end of the account only while
        // the object has one (the links stay)
        let refs: BTreeMap<&String, Vec<&String>> = o
            .refs
            .iter()
            .filter(|(k, _)| k.as_str() != "groupMemberships" || o.types.contains_key(ACCOUNT))
            .map(|(k, v)| (k, v.iter().filter(|x| !self.hidden.contains(x)).collect()))
            .collect();
        Ok(json!({ "id": id, "rooms": o.rooms, "parts": parts, "references": refs, "_version": 1 }))
    }

    fn query(&self, t: &str, filter: &Value) -> Value {
        let ids = self.of_type(t);
        if let Some(eq) = filter["equals"].as_object() {
            let hits: Vec<Value> = ids
                .iter()
                .filter(|id| {
                    let attrs = &self.objs[*id].types[t];
                    eq.iter().all(|(k, v)| &attrs[k] == v)
                })
                .map(|id| json!({ "id": id }))
                .collect();
            return json!(hits);
        }
        let after = filter["after"].as_str().unwrap_or("");
        let limit = filter["limit"].as_u64().unwrap_or(100) as usize;
        let rest: Vec<&String> = ids.iter().filter(|id| id.as_str() > after).collect();
        let page: Vec<&String> = rest.iter().take(limit).copied().collect();
        let next = if rest.len() > limit {
            json!(page.last())
        } else {
            Value::Null
        };
        json!({ "items": page.iter().map(|id| json!({ "id": id })).collect::<Vec<_>>(), "next": next })
    }
}

fn ends(w: &World, id: &str, end: &str, offset: u32, limit: u32) -> Result<Vec<String>, String> {
    let v = w.view(id)?;
    Ok(v["references"][end]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect::<Vec<String>>()
        })
        .unwrap_or_default()
        .into_iter()
        .skip(offset as usize)
        .take(limit as usize)
        .collect())
}

fn module_rooms() -> Value {
    json!({ "members": "r-members", "members/departments": "r-deps", "members-board": "r-board" })
}

impl Host for Fake {
    /// At most two at a time, so that a test sees more than one page.
    fn blockers(&self, ids: &[&str]) -> Result<Value, String> {
        let w = self.w.borrow();
        let all: Vec<&Value> = w
            .left
            .iter()
            .filter(|b| ids.iter().any(|i| b["target"] == *i))
            .collect();
        let page: Vec<&&Value> = all.iter().take(2).collect();
        Ok(json!({ "blockers": page, "total": all.len(), "more_hidden": false }))
    }
    fn me(&self) -> String {
        self.me.clone()
    }
    fn get(&self, id: &str) -> Result<Value, String> {
        self.reads.borrow_mut().push(id.into());
        self.w.borrow().view(id)
    }
    fn ends(&self, id: &str, end: &str, offset: u32, limit: u32) -> Result<Vec<String>, String> {
        ends(&self.w.borrow(), id, end, offset, limit)
    }
    fn order(&self, ops: &Value) -> Result<Value, String> {
        self.w.borrow_mut().apply(ops)
    }
    /// As the kernel answers the caller: `create@ns:Type` on a room says whether an object of
    /// the type may be created in it, also when the caller cannot read the room; any other
    /// question on an object the caller cannot read answers `false`.
    fn may(&self, id: &str, art: &str) -> Result<bool, String> {
        self.asked.borrow_mut().push((id.into(), art.into()));
        if art.starts_with("create@") && self.w.borrow().has(id, ROOM) {
            return Ok(self.caller_may
                && id == "r-members"
                && art == format!("create@{DEPARTMENT}"));
        }
        Ok(self.caller_may && self.caller_reads.iter().any(|r| r == id))
    }
    fn query(&self, t: &str, filter: &Value) -> Result<Value, String> {
        Ok(self.w.borrow().query(t, filter))
    }
    fn rooms(&self) -> Result<Value, String> {
        Ok(module_rooms())
    }
    fn system(&self) -> Result<Box<dyn Host + '_>, String> {
        self.carriers.borrow_mut().push("system".into());
        Ok(Box::new(Sys(self)))
    }
    fn lookup(&self) -> Result<Box<dyn Host + '_>, String> {
        self.carriers.borrow_mut().push("lookup".into());
        Ok(Box::new(Look(self)))
    }
}

/// The carrier `lookup` with the rights of its profile: it reads persons anywhere below the root
/// and the module's types in `members` and below, and writes nothing.
struct Look<'a>(&'a Fake);

impl Look<'_> {
    fn in_members(w: &World, room: &str) -> bool {
        let mut r = room.to_string();
        for _ in 0..16 {
            if r == "r-members" {
                return true;
            }
            match w
                .objs
                .get(&r)
                .and_then(|o| o.refs.get("parent"))
                .and_then(|p| p.first())
            {
                Some(p) => r = p.clone(),
                None => return false,
            }
        }
        false
    }

    fn readable(&self, id: &str) -> bool {
        let w = self.0.w.borrow();
        let Some(o) = w.objs.get(id) else {
            return false;
        };
        if o.types.contains_key(PERSON) {
            return true;
        }
        [MEMBER, MEMBERSHIP, FEE_CLASS, DEPARTMENT]
            .iter()
            .any(|t| o.types.contains_key(*t))
            && o.rooms.iter().any(|r| Self::in_members(&w, r))
    }

    fn denied() -> String {
        error("rights.denied", 404, "no right", "", json!({}))
    }
}

impl Host for Look<'_> {
    fn blockers(&self, ids: &[&str]) -> Result<Value, String> {
        self.0.blockers(ids)
    }
    fn me(&self) -> String {
        "lookup".into()
    }
    fn get(&self, id: &str) -> Result<Value, String> {
        if !self.readable(id) {
            return Err(not_found());
        }
        let mut v = self.0.get(id)?;
        if let Some(refs) = v["references"].as_object_mut() {
            for list in refs.values_mut() {
                if let Some(a) = list.as_array_mut() {
                    a.retain(|x| x.as_str().is_some_and(|x| self.readable(x)));
                }
            }
        }
        Ok(v)
    }
    fn ends(&self, id: &str, end: &str, offset: u32, limit: u32) -> Result<Vec<String>, String> {
        if !self.readable(id) {
            return Err(not_found());
        }
        let all = self.0.ends(id, end, 0, u32::MAX)?;
        Ok(all
            .into_iter()
            .filter(|x| self.readable(x))
            .skip(offset as usize)
            .take(limit as usize)
            .collect())
    }
    fn order(&self, _ops: &Value) -> Result<Value, String> {
        Err(Self::denied())
    }
    fn may(&self, id: &str, art: &str) -> Result<bool, String> {
        Ok(art.starts_with("read") && self.readable(id))
    }
    fn query(&self, t: &str, filter: &Value) -> Result<Value, String> {
        let mut v = self.0.query(t, filter)?;
        let keep = |x: &Value| x["id"].as_str().is_some_and(|x| self.readable(x));
        if let Some(a) = v.as_array_mut() {
            a.retain(keep);
        } else if let Some(a) = v["items"].as_array_mut() {
            a.retain(keep);
        }
        Ok(v)
    }
    fn rooms(&self) -> Result<Value, String> {
        Ok(module_rooms())
    }
    fn system(&self) -> Result<Box<dyn Host + '_>, String> {
        Err(Self::denied())
    }
    fn lookup(&self) -> Result<Box<dyn Host + '_>, String> {
        Ok(Box::new(Look(self.0)))
    }
}

impl Host for Sys<'_> {
    fn blockers(&self, ids: &[&str]) -> Result<Value, String> {
        self.0.blockers(ids)
    }
    fn me(&self) -> String {
        "system".into()
    }
    fn get(&self, id: &str) -> Result<Value, String> {
        self.0.get(id)
    }
    fn ends(&self, id: &str, end: &str, offset: u32, limit: u32) -> Result<Vec<String>, String> {
        self.0.ends(id, end, offset, limit)
    }
    fn order(&self, ops: &Value) -> Result<Value, String> {
        self.0.order(ops)
    }
    fn may(&self, _id: &str, _art: &str) -> Result<bool, String> {
        Ok(true)
    }
    fn query(&self, t: &str, filter: &Value) -> Result<Value, String> {
        self.0.query(t, filter)
    }
    fn rooms(&self) -> Result<Value, String> {
        Ok(module_rooms())
    }
    fn system(&self) -> Result<Box<dyn Host + '_>, String> {
        Ok(Box::new(Sys(self.0)))
    }
    fn lookup(&self) -> Result<Box<dyn Host + '_>, String> {
        Ok(Box::new(Sys(self.0)))
    }
}

/// A tenant with the module's rooms, nothing else.
fn tenant() -> Fake {
    let mut w = World::default();
    w.put("root", "root", json!({ ROOM: { "name": "root" } }));
    for (id, name) in [
        ("r-members", "members"),
        ("r-deps", "departments"),
        ("r-board", "members-board"),
    ] {
        w.put(id, "root", json!({ ROOM: { "name": name } }));
    }
    w.link("base:Room.parent", "r-deps", "r-members");
    Fake {
        w: RefCell::new(w),
        me: "nobody".into(),
        caller_may: true,
        caller_reads: vec![],
        asked: RefCell::new(vec![]),
        reads: RefCell::new(vec![]),
        carriers: RefCell::new(vec![]),
    }
}

impl Fake {
    /// Run `f` as the hooks of one order: the calls of `order` in it share the order's local names.
    fn in_one_order<T>(&self, f: impl FnOnce() -> T) -> T {
        self.w.borrow_mut().one_order = true;
        self.w.borrow_mut().order_names.clear();
        let out = f();
        self.w.borrow_mut().one_order = false;
        out
    }

    /// A person in the room `members`, optionally a member and with an account.
    fn person(&self, id: &str, last: &str, member: bool, account: bool) {
        let mut types = json!({ PERSON: { "lastName": last, "firstName": "Alex" } });
        if member {
            types[MEMBER] =
                json!({ "memberNumber": format!("M-{id}"), "salutation": format!("Dear {last}") });
        }
        if account {
            types[ACCOUNT] = json!({ "login": id });
        }
        self.w.borrow_mut().put(id, "r-members", types);
    }

    fn give_account(&self, id: &str) {
        let mut w = self.w.borrow_mut();
        let o = w.objs.get_mut(id).unwrap();
        o.types.insert(ACCOUNT.into(), json!({ "login": id }));
    }

    fn take_part(&self, id: &str, t: &str) {
        let mut w = self.w.borrow_mut();
        w.objs.get_mut(id).unwrap().types.remove(t);
    }

    fn attach_member(&self, id: &str) {
        let mut w = self.w.borrow_mut();
        let o = w.objs.get_mut(id).unwrap();
        o.types
            .insert(MEMBER.into(), json!({ "memberNumber": format!("M-{id}") }));
    }

    /// A department as `create` leaves it, before the hooks: no room yet.
    fn department(&self, id: &str, name: &str, heads: &[&str]) {
        let mut w = self.w.borrow_mut();
        w.put(id, "r-members", json!({ DEPARTMENT: { "name": name } }));
        for h in heads {
            w.link("members:Department.heads", id, h);
        }
    }

    fn link(&self, reference: &str, from: &str, to: &str) {
        self.w.borrow_mut().link(reference, from, to);
    }

    fn unlink(&self, reference: &str, from: &str, to: &str) {
        self.w.borrow_mut().unlink(reference, from, to);
    }

    /// Delete as a user's order would, before the `after` hooks run.
    fn remove(&self, id: &str) {
        self.w.borrow_mut().delete(id).unwrap();
    }

    fn hide(&self, id: &str) {
        self.w.borrow_mut().hidden.push(id.into());
    }

    fn order_count(&self) -> usize {
        self.w.borrow().orders.len()
    }

    fn last_order(&self) -> Value {
        self.w
            .borrow()
            .orders
            .last()
            .cloned()
            .unwrap_or(Value::Null)
    }

    fn has(&self, id: &str, t: &str) -> bool {
        self.w.borrow().has(id, t)
    }

    fn refs(&self, id: &str, end: &str) -> Vec<String> {
        self.w.borrow().objs[id]
            .refs
            .get(end)
            .cloned()
            .unwrap_or_default()
    }

    fn attr(&self, id: &str, t: &str, key: &str) -> Value {
        self.w.borrow().objs[id].types[t][key].clone()
    }

    fn rooms_of(&self, id: &str) -> Vec<String> {
        self.w.borrow().objs[id].rooms.clone()
    }

    fn group(&self, name: &str) -> Option<String> {
        let w = self.w.borrow();
        w.of_type(GROUP)
            .into_iter()
            .find(|g| w.objs[g].types[GROUP]["name"] == name)
    }

    /// The members of a group, sorted, duplicates kept.
    fn group_members(&self, name: &str) -> Vec<String> {
        let Some(g) = self.group(name) else {
            return vec![];
        };
        let mut out: Vec<String> = self
            .refs(&g, "memberships")
            .iter()
            .flat_map(|m| self.refs(m, "member"))
            .collect();
        out.sort();
        out
    }

    /// Profiles assigned to a group, as `(profile, room, profileRooms)`.
    fn assignments(&self, group: &str) -> Vec<(String, String, Value)> {
        self.refs(group, "assignments")
            .iter()
            .map(|a| {
                (
                    self.attr(a, ASSIGNMENT, "profile")
                        .as_str()
                        .unwrap()
                        .to_string(),
                    self.rooms_of(a)[0].clone(),
                    self.attr(a, ASSIGNMENT, "profileRooms"),
                )
            })
            .collect()
    }

    fn count(&self, t: &str) -> usize {
        self.w.borrow().of_type(t).len()
    }
}

fn hook(id: &str, on: &str) -> Value {
    json!({ "phase": "after", "on": on, "type": DEPARTMENT, "id": id })
}

fn error_id(e: &str) -> String {
    serde_json::from_str::<Value>(e).unwrap()["error_id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn ops_of(order: &Value) -> Vec<Value> {
    order.as_array().cloned().unwrap_or_default()
}

#[test]
fn a_deleted_department_is_released_from_all_its_members_and_from_nothing_else() {
    let f = tenant();
    let held = |object: &str, t: &str, field: &str, target: &str| json!({ "object": object, "type": t, "field": field, "target": target });
    let foreign = held("x", "other:Thing", "department", "d1");
    // a deleted person: the other direction
    f.w.borrow_mut().left = vec![held("d1", DEPARTMENT, "members", "p1")];
    sync_members_of_deleted(&f, "p1", "detach");
    assert_eq!(f.w.borrow().left.len(), 1, "the person is still there");
    sync_members_of_deleted(&f, "p1", "delete");
    assert!(f.w.borrow().left.is_empty());
    let other = held("p1", MEMBER, "departments", "d2");
    f.w.borrow_mut().left = ["p1", "p2", "p3"]
        .map(|p| held(p, MEMBER, "departments", "d1"))
        .into_iter()
        .chain([foreign.clone(), other.clone()])
        .collect();
    crate::structure::release(&f, "d1").unwrap();
    assert_eq!(f.w.borrow().left, [foreign, other]);
}

fn sync_members_of_deleted(f: &Fake, id: &str, op: &str) {
    let params = json!({ "phase": "after", "on": "delete", "type": MEMBER, "id": id, "op": { "op": op, "id": id } });
    crate::members::sync_members(f, &params).unwrap();
}
