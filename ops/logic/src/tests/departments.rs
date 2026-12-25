use super::*;
use crate::departments::*;

/// Delete a department as a user's order does, then run the filter hook on leaving with the
/// state before the delete as `old` (here with the room; the registrar would not see it).
fn delete_department(f: &Fake, id: &str) -> Result<Value, String> {
    let old = f.get(id).unwrap_or(Value::Null);
    if !old.is_null() {
        f.remove(id);
    }
    close_department(
        f,
        &json!({ "phase": "after", "on": "leave", "filter": "@anyDepartment", "type": DEPARTMENT,
                 "id": id, "deleted": true, "old": old }),
    )
}

#[test]
fn close_department_ignores_a_leave_without_delete() {
    let f = with_heads();
    f.department("d1", "Rowing", &[]);
    department_room(&f, &hook("d1", "create")).unwrap();
    let n = f.order_count();
    let out = close_department(&f, &hook("d1", "leave")).unwrap();
    assert_eq!(out["closed"], false);
    assert_eq!(f.order_count(), n);
}

/// A tenant with heads: `h1` and `h2` with an account, `h3` without.
fn with_heads() -> Fake {
    let f = tenant();
    f.person("h1", "Adams", true, true);
    f.person("h2", "Baker", false, true);
    f.person("h3", "Clark", true, false);
    f
}

// --- departmentRoom

#[test]
fn department_room_builds_room_group_and_assignment() {
    let f = with_heads();
    f.department("d1", "Rowing", &["h1"]);
    let out = department_room(&f, &hook("d1", "create")).unwrap();

    let room = f.refs("d1", "room");
    assert_eq!(room.len(), 1, "the end room is linked");
    let room = &room[0];
    assert_eq!(
        f.attr(room, ROOM, "name"),
        "Rowing",
        "the room carries the name alone"
    );
    assert_eq!(f.refs(room, "parent"), vec!["r-deps".to_string()]);

    let group = f.group("members:department:d1").expect("group by its name");
    assert_eq!(
        f.rooms_of(&group),
        vec![room.clone()],
        "the group lies in the room"
    );
    assert_eq!(
        f.assignments(&group),
        vec![(HEAD_PROFILE.to_string(), room.clone(), json!(false))]
    );
    assert_eq!(f.group_members("members:department:d1"), vec!["h1"]);
    assert_eq!(out["added"], json!(["h1"]));
}

#[test]
fn department_room_links_room_in_the_same_order() {
    let f = with_heads();
    f.department("d1", "Rowing", &[]);
    department_room(&f, &hook("d1", "create")).unwrap();
    assert_eq!(f.order_count(), 1, "one order call");
    let ops = ops_of(&f.last_order());
    let create = ops
        .iter()
        .position(|o| o["op"] == "create" && o["types"].get(ROOM).is_some())
        .expect("room created");
    let link = ops
        .iter()
        .position(|o| o["reference"] == "members:Department.room")
        .expect("end linked");
    assert!(create < link);
    assert_eq!(ops[link]["to"], ops[create]["ref"]);
}

#[test]
fn department_room_second_run_writes_nothing() {
    let f = with_heads();
    f.department("d1", "Rowing", &["h1", "h2"]);
    department_room(&f, &hook("d1", "create")).unwrap();
    let n = f.order_count();
    let out = department_room(&f, &hook("d1", "create")).unwrap();
    assert_eq!(f.order_count(), n);
    assert_eq!(out["added"], json!([]));
    assert_eq!(out["removed"], json!([]));
}

#[test]
fn hooks_refuse_calls_without_an_event() {
    let f = with_heads();
    f.department("d1", "Rowing", &[]);
    for r in [
        department_room(&f, &json!({ "id": "d1" })),
        sync_heads(&f, &json!({ "id": "d1" })),
        close_department(&f, &json!({ "id": "d1", "deleted": true })),
    ] {
        assert_eq!(error_id(&r.unwrap_err()), "members.hook_only");
    }
    assert_eq!(f.order_count(), 0);
}

// --- syncHeads

#[test]
fn sync_heads_adds_and_removes() {
    let f = with_heads();
    f.department("d1", "Rowing", &["h1"]);
    department_room(&f, &hook("d1", "create")).unwrap();

    f.link("members:Department.heads", "d1", "h2");
    let out = sync_heads(&f, &hook("d1", "link")).unwrap();
    assert_eq!(out["added"], json!(["h2"]));
    assert_eq!(f.group_members("members:department:d1"), vec!["h1", "h2"]);

    f.unlink("members:Department.heads", "d1", "h1");
    let out = sync_heads(&f, &hook("d1", "unlink")).unwrap();
    assert_eq!(out["removed"], json!(["h1"]));
    assert_eq!(f.group_members("members:department:d1"), vec!["h2"]);
}

#[test]
fn sync_heads_ends_duplicate_memberships() {
    let f = with_heads();
    f.department("d1", "Rowing", &["h1"]);
    department_room(&f, &hook("d1", "create")).unwrap();
    // a second membership of the same head, e.g. from a repeated repair by hand
    let g = f.group("members:department:d1").unwrap();
    let room = f.rooms_of(&g)[0].clone();
    f.w.borrow_mut()
        .apply(&json!([
            { "op": "create", "ref": "m", "room": room, "types": { GROUP_MEMBERSHIP: {} } },
            { "op": "link", "reference": "base:GroupMembership.group", "from": "m", "to": g },
            { "op": "link", "reference": "base:GroupMembership.member", "from": "m", "to": "h1" },
        ]))
        .unwrap();
    assert_eq!(f.group_members("members:department:d1"), vec!["h1", "h1"]);
    let out = sync_heads(&f, &hook("d1", "link")).unwrap();
    assert_eq!(f.group_members("members:department:d1"), vec!["h1"]);
    assert_eq!(out["removed"], json!([]), "the head stays a member");
}

#[test]
fn sync_heads_counts_a_head_linked_twice_once() {
    let f = with_heads();
    f.department("d1", "Rowing", &["h1", "h1"]);
    department_room(&f, &hook("d1", "create")).unwrap();
    assert_eq!(f.group_members("members:department:d1"), vec!["h1"]);
}

#[test]
fn sync_heads_passes_over_heads_without_account() {
    let f = with_heads();
    f.department("d1", "Rowing", &["h1", "h3"]);
    let out = department_room(&f, &hook("d1", "create")).unwrap();
    assert_eq!(f.group_members("members:department:d1"), vec!["h1"]);
    assert_eq!(out["withoutAccount"], json!(["h3"]));
}

#[test]
fn sync_heads_before_department_room_gives_the_same_state() {
    let f = with_heads();
    f.department("d1", "Rowing", &["h1"]);
    sync_heads(&f, &hook("d1", "link")).unwrap();
    let n = f.order_count();
    department_room(&f, &hook("d1", "create")).unwrap();
    assert_eq!(
        f.order_count(),
        n,
        "departmentRoom finds everything in place"
    );
    assert_eq!(f.refs("d1", "room").len(), 1);
    assert_eq!(
        f.count(ROOM),
        5,
        "root, three module rooms and one department room"
    );
    assert_eq!(f.group_members("members:department:d1"), vec!["h1"]);
}

// --- closeDepartment

#[test]
fn close_department_finds_the_room_over_the_group() {
    let f = with_heads();
    f.department("d1", "Rowing", &["h1", "h2"]);
    department_room(&f, &hook("d1", "create")).unwrap();
    let room = f.refs("d1", "room")[0].clone();
    let group = f.group("members:department:d1").unwrap();

    let out = delete_department(&f, "d1").unwrap();
    assert_eq!(out["closed"], true);
    assert_eq!(out["room"], json!(room));
    assert!(f.group("members:department:d1").is_none());
    assert!(!f.has(&room, ROOM), "the room is deleted");
    assert!(!f.has(&group, GROUP));
    assert_eq!(f.count(ASSIGNMENT), 0, "the assignment ends with the group");
    assert_eq!(
        f.count(GROUP_MEMBERSHIP),
        0,
        "memberships end with the group"
    );
    assert!(f.has("h1", PERSON) && f.has("h2", PERSON), "persons stay");
}

#[test]
fn close_department_with_the_same_room_name_as_another() {
    let f = with_heads();
    f.department("d1", "Rowing", &["h1"]);
    department_room(&f, &hook("d1", "create")).unwrap();
    f.department("d2", "Rowing club", &["h2"]);
    department_room(&f, &hook("d2", "create")).unwrap();
    // d2 is renamed; the room keeps its name. A new department takes the old name.
    f.w.borrow_mut()
        .objs
        .get_mut("d2")
        .unwrap()
        .types
        .insert(DEPARTMENT.into(), json!({ "name": "Sailing" }));
    f.department("d3", "Rowing club", &[]);
    department_room(&f, &hook("d3", "create")).unwrap();
    let r2 = f.refs("d2", "room")[0].clone();
    let r3 = f.refs("d3", "room")[0].clone();
    assert_eq!(f.attr(&r2, ROOM, "name"), f.attr(&r3, ROOM, "name"));

    delete_department(&f, "d3").unwrap();
    assert!(f.has(&r2, ROOM), "the other room with the same name stays");
    assert!(!f.has(&r3, ROOM));
    assert!(f.group("members:department:d2").is_some());
    assert!(f.group("members:department:d1").is_some());
}

#[test]
fn close_department_without_group_does_nothing() {
    let f = with_heads();
    let out = delete_department(&f, "d9").unwrap();
    assert_eq!(out["closed"], false);
    assert_eq!(f.order_count(), 0);
}

#[test]
fn close_department_keeps_a_room_outside_the_departments() {
    let f = with_heads();
    // a group of the same name in the room members, e.g. made by hand
    f.w.borrow_mut()
        .apply(&json!([{ "op": "create", "ref": "g", "room": "r-members", "types": { GROUP: { "name": "members:department:d9" } } }]))
        .unwrap();
    delete_department(&f, "d9").unwrap();
    assert!(f.group("members:department:d9").is_none());
    assert!(f.has("r-members", ROOM));
}

#[test]
fn sync_heads_keeps_a_head_the_module_cannot_read() {
    let f = with_heads();
    f.department("d1", "Rowing", &["h1", "h2"]);
    department_room(&f, &hook("d1", "create")).unwrap();
    let g = f.group("members:department:d1").unwrap();
    let m2 = f
        .refs("h2", "groupMemberships")
        .into_iter()
        .find(|m| f.refs(m, "group") == vec![g.clone()])
        .unwrap();
    f.hide("h2");
    let out = sync_heads(&f, &hook("d1", "link")).unwrap();
    assert_eq!(out["removed"], json!([]));
    assert_eq!(out["unreadable"], json!([m2]), "the membership is named");
    assert_eq!(f.group_members("members:department:d1"), vec!["h1", "h2"]);
}

#[test]
fn close_department_without_group_takes_the_room_from_old() {
    let f = with_heads();
    f.department("d1", "Rowing", &[]);
    department_room(&f, &hook("d1", "create")).unwrap();
    let room = f.refs("d1", "room")[0].clone();
    let g = f.group("members:department:d1").unwrap();
    f.remove(&g);
    let out = delete_department(&f, "d1").unwrap();
    assert_eq!(out["closed"], true);
    assert_eq!(out["group"], Value::Null);
    assert!(!f.has(&room, ROOM));
}

#[test]
fn group_members_passes_on_errors_other_than_not_found() {
    struct Failing<'a>(&'a Fake);
    impl Host for Failing<'_> {
        fn blockers(&self, ids: &[&str]) -> Result<Value, String> {
            self.0.blockers(ids)
        }
        fn me(&self) -> String {
            self.0.me()
        }
        fn get(&self, id: &str) -> Result<Value, String> {
            if self.0.has(id, GROUP_MEMBERSHIP) {
                return Err(error("module.timeout", 400, "deadline", "", json!({})));
            }
            self.0.get(id)
        }
        fn ends(&self, id: &str, end: &str, o: u32, l: u32) -> Result<Vec<String>, String> {
            self.0.ends(id, end, o, l)
        }
        fn order(&self, ops: &Value) -> Result<Value, String> {
            self.0.order(ops)
        }
        fn may(&self, id: &str, art: &str) -> Result<bool, String> {
            self.0.may(id, art)
        }
        fn query(&self, t: &str, filter: &Value) -> Result<Value, String> {
            self.0.query(t, filter)
        }
        fn rooms(&self) -> Result<Value, String> {
            self.0.rooms()
        }
        fn system(&self) -> Result<Box<dyn Host + '_>, String> {
            Ok(Box::new(Failing(self.0)))
        }
        fn lookup(&self) -> Result<Box<dyn Host + '_>, String> {
            Ok(Box::new(Failing(self.0)))
        }
    }
    let f = with_heads();
    f.department("d1", "Rowing", &["h1"]);
    department_room(&f, &hook("d1", "create")).unwrap();
    let g = f.group("members:department:d1").unwrap();
    let e = crate::structure::group_members(&Failing(&f), &g).unwrap_err();
    assert_eq!(error_id(&e), "module.timeout");
}

#[test]
fn close_department_without_group_and_room_in_old_reports_it() {
    let f = with_heads();
    f.department("d1", "Rowing", &[]);
    department_room(&f, &hook("d1", "create")).unwrap();
    let room = f.refs("d1", "room")[0].clone();
    let g = f.group("members:department:d1").unwrap();
    f.remove(&g);
    f.remove("d1");
    let n = f.order_count();
    let out = close_department(
        &f,
        &json!({ "phase": "after", "on": "leave", "filter": "@anyDepartment", "type": DEPARTMENT,
                 "id": "d1", "deleted": true, "old": { "references": {} } }),
    )
    .unwrap();
    assert_eq!(out["closed"], false);
    assert_eq!(out["room"], Value::Null);
    assert!(
        f.has(&room, ROOM),
        "the room is left for the tenant administrator"
    );
    assert_eq!(f.order_count(), n);
}

// --- several hook runs in one order: local names do not collide

#[test]
fn two_departments_in_one_order() {
    let f = with_heads();
    f.department("d1", "Rowing", &["h1"]);
    f.department("d2", "Sailing", &["h1", "h2"]);
    f.in_one_order(|| {
        department_room(&f, &hook("d1", "create")).unwrap();
        department_room(&f, &hook("d2", "create")).unwrap();
        sync_heads(&f, &hook("d1", "link")).unwrap();
        sync_heads(&f, &hook("d2", "link")).unwrap();
    });
    assert_eq!(f.refs("d1", "room").len(), 1);
    assert_eq!(f.refs("d2", "room").len(), 1);
    assert_ne!(f.refs("d1", "room"), f.refs("d2", "room"));
    assert_eq!(f.group_members("members:department:d1"), vec!["h1"]);
    assert_eq!(f.group_members("members:department:d2"), vec!["h1", "h2"]);
}

#[test]
fn heads_linked_one_by_one_in_the_order_that_creates_the_department() {
    let f = with_heads();
    f.department("d1", "Rowing", &[]);
    f.in_one_order(|| {
        department_room(&f, &hook("d1", "create")).unwrap();
        f.link("members:Department.heads", "d1", "h1");
        sync_heads(&f, &hook("d1", "link")).unwrap();
        f.link("members:Department.heads", "d1", "h2");
        sync_heads(&f, &hook("d1", "link")).unwrap();
    });
    assert_eq!(f.group_members("members:department:d1"), vec!["h1", "h2"]);
}

#[test]
fn the_test_kernel_refuses_a_local_name_used_twice_in_one_order() {
    let f = tenant();
    let create = json!([{ "op": "create", "ref": "x", "room": "r-members", "types": { GROUP: { "name": "a" } } }]);
    let e = f.in_one_order(|| {
        f.order(&create).unwrap();
        f.order(&create).unwrap_err()
    });
    assert_eq!(error_id(&e), "order.duplicate_ref");
    // orders of their own each have their own names
    f.order(&create).unwrap();
    f.order(&create).unwrap();
}

#[test]
fn a_head_linked_unlinked_and_linked_again_in_one_order_repeats_a_name() {
    // the limit of names made from ids: the membership is created twice with the same name; the
    // kernel refuses the order until it keeps local names per call of `order`
    let f = with_heads();
    f.department("d1", "Rowing", &[]);
    department_room(&f, &hook("d1", "create")).unwrap();
    let e = f.in_one_order(|| {
        f.link("members:Department.heads", "d1", "h1");
        sync_heads(&f, &hook("d1", "link")).unwrap();
        f.unlink("members:Department.heads", "d1", "h1");
        sync_heads(&f, &hook("d1", "unlink")).unwrap();
        f.link("members:Department.heads", "d1", "h1");
        sync_heads(&f, &hook("d1", "link")).unwrap_err()
    });
    assert_eq!(error_id(&e), "order.duplicate_ref");
}
