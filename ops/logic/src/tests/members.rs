use super::*;
use crate::departments::department_room;
use crate::members::*;

fn member_hook(id: &str, on: &str) -> Value {
    json!({ "phase": "after", "on": on, "type": MEMBER, "id": id })
}

fn account_hook(id: &str, on: &str) -> Value {
    json!({ "phase": "after", "on": on, "type": ACCOUNT, "id": id })
}

// --- guardPerson

#[test]
fn a_member_part_is_taken_off_but_the_person_needs_its_own_right() {
    let mut f = tenant();
    let hook = |op: &str| json!({ "phase": "before", "on": "delete", "type": MEMBER, "id": "a", "op": { "op": op, "id": "a" } });
    f.person("a", "Adams", true, true);
    f.caller_may = false;
    guard_person(&f, &hook("detach")).unwrap();
    assert_eq!(
        error_id(&guard_person(&f, &hook("delete")).unwrap_err()),
        "members.person_stays"
    );
    assert_eq!(
        f.asked.borrow().last().unwrap(),
        &("a".to_string(), "delete@base:Person".to_string())
    );
    f.caller_may = true;
    f.caller_reads.push("a".into());
    guard_person(&f, &hook("delete")).unwrap();
    assert!(
        guard_person(&f, &json!({ "id": "a" })).is_err(),
        "only as a hook"
    );
}

// --- syncMembers

#[test]
fn sync_members_creates_the_group_with_its_assignment() {
    let f = tenant();
    f.person("a", "Adams", true, true);
    let out = sync_members(&f, &member_hook("a", "create")).unwrap();
    assert_eq!(out["added"], json!(["a"]));
    let g = f.group(MEMBERS_GROUP).unwrap();
    assert_eq!(f.rooms_of(&g), vec!["r-members".to_string()]);
    assert_eq!(
        f.assignments(&g),
        vec![(
            MEMBER_PROFILE.to_string(),
            "r-members".to_string(),
            json!(false)
        )]
    );
    assert_eq!(f.group_members(MEMBERS_GROUP), vec!["a"]);
}

#[test]
fn sync_members_attach_and_detach() {
    let f = tenant();
    f.person("a", "Adams", false, true);
    f.attach_member("a");
    sync_members(&f, &member_hook("a", "create")).unwrap();
    assert_eq!(f.group_members(MEMBERS_GROUP), vec!["a"]);
    let n = f.order_count();
    sync_members(&f, &member_hook("a", "create")).unwrap();
    assert_eq!(f.order_count(), n, "a second run writes nothing");

    f.take_part("a", MEMBER);
    let out = sync_members(&f, &member_hook("a", "delete")).unwrap();
    assert_eq!(out["removed"], json!(["a"]));
    assert!(f.group_members(MEMBERS_GROUP).is_empty());
    assert!(f.has("a", PERSON), "the person stays");
}

#[test]
fn sync_members_without_account_is_no_error() {
    let f = tenant();
    f.person("b", "Baker", true, false);
    let out = sync_members(&f, &member_hook("b", "create")).unwrap();
    assert_eq!(out["withoutAccount"], json!(["b"]));
    assert!(f.group_members(MEMBERS_GROUP).is_empty());
    f.take_part("b", MEMBER);
    let out = sync_members(&f, &member_hook("b", "delete")).unwrap();
    assert_eq!(out["removed"], json!([]));
}

#[test]
fn sync_members_after_the_whole_object_is_deleted() {
    let f = tenant();
    f.person("a", "Adams", true, true);
    sync_members(&f, &member_hook("a", "create")).unwrap();
    let n = f.order_count();
    // the kernel ends the memberships of a deleted object with it
    f.w.borrow_mut().objs.remove("a");
    let out = sync_members(&f, &member_hook("a", "delete")).unwrap();
    assert_eq!(f.order_count(), n, "nothing to write");
    assert_eq!(out["removed"], json!([]));
}

#[test]
fn sync_members_reads_only_the_persons_own_memberships() {
    let f = tenant();
    for p in ["a", "b", "c"] {
        f.person(p, "Adams", true, true);
        sync_members(&f, &member_hook(p, "create")).unwrap();
    }
    let others: Vec<String> = f
        .refs("b", "groupMemberships")
        .into_iter()
        .chain(f.refs("c", "groupMemberships"))
        .collect();
    f.reads.borrow_mut().clear();
    f.take_part("a", MEMBER);
    sync_members(&f, &member_hook("a", "delete")).unwrap();
    assert!(
        !f.reads.borrow().iter().any(|r| others.contains(r)),
        "no membership of another person is read"
    );
    assert_eq!(f.group_members(MEMBERS_GROUP), vec!["b", "c"]);
}

// --- syncAccount

#[test]
fn sync_account_puts_a_new_account_into_its_groups() {
    let f = tenant();
    f.person("h", "Hill", true, false);
    f.department("d1", "Rowing", &["h"]);
    let out = department_room(&f, &hook("d1", "create")).unwrap();
    assert_eq!(out["withoutAccount"], json!(["h"]));

    f.give_account("h");
    let out = sync_account(&f, &account_hook("h", "create")).unwrap();
    assert_eq!(out["added"], json!(["h", "h"]));
    assert_eq!(f.group_members(MEMBERS_GROUP), vec!["h"]);
    assert_eq!(f.group_members("members:department:d1"), vec!["h"]);

    let n = f.order_count();
    sync_account(&f, &account_hook("h", "create")).unwrap();
    assert_eq!(f.order_count(), n, "a second run writes nothing");

    f.take_part("h", ACCOUNT);
    let out = sync_account(&f, &account_hook("h", "delete")).unwrap();
    assert_eq!(out["removed"], json!(["h", "h"]));
    assert!(f.group_members(MEMBERS_GROUP).is_empty());
    assert!(f.group_members("members:department:d1").is_empty());
}

#[test]
fn sync_account_ends_only_the_memberships_of_the_person_who_lost_the_account() {
    let f = tenant();
    f.person("a", "Abel", true, true);
    f.person("h", "Hill", false, true);
    f.person("k", "Kay", true, true);
    f.department("d1", "Rowing", &["h", "k"]);
    department_room(&f, &hook("d1", "create")).unwrap();
    for p in ["a", "k"] {
        sync_account(&f, &account_hook(p, "create")).unwrap();
    }
    assert_eq!(f.group_members(MEMBERS_GROUP), vec!["a", "k"]);
    assert_eq!(f.group_members("members:department:d1"), vec!["h", "k"]);

    // a head without the member part
    f.take_part("h", ACCOUNT);
    let out = sync_account(&f, &account_hook("h", "delete")).unwrap();
    assert_eq!(out["removed"], json!(["h"]));
    assert_eq!(f.group_members("members:department:d1"), vec!["k"]);
    assert_eq!(f.group_members(MEMBERS_GROUP), vec!["a", "k"]);

    // a member who is no head
    f.take_part("a", ACCOUNT);
    let out = sync_account(&f, &account_hook("a", "delete")).unwrap();
    assert_eq!(out["removed"], json!(["a"]));
    assert_eq!(f.group_members(MEMBERS_GROUP), vec!["k"]);
    assert_eq!(f.group_members("members:department:d1"), vec!["k"]);
}

#[test]
fn sync_account_passes_over_unreadable_and_unrelated_persons() {
    let f = tenant();
    f.person("x", "Xu", false, true);
    let out = sync_account(&f, &account_hook("x", "create")).unwrap();
    assert_eq!(
        out,
        json!({ "added": [], "removed": [], "withoutAccount": [], "unreadable": [] })
    );
    f.person("y", "Young", true, true);
    f.hide("y");
    sync_account(&f, &account_hook("y", "create")).unwrap();
    assert_eq!(f.order_count(), 0);
}

// --- syncAccounts

#[test]
fn sync_accounts_needs_the_registrar() {
    let mut f = tenant();
    f.caller_may = false;
    f.person("a", "Adams", true, true);
    let e = sync_accounts(&f, &json!({})).unwrap_err();
    assert_eq!(error_id(&e), "members.not_allowed");
    assert_eq!(f.order_count(), 0);
}

#[test]
fn sync_accounts_takes_no_parameters() {
    let f = tenant();
    f.person("a", "Adams", true, true);
    for params in [
        json!({ "id": "a" }),
        json!("a"),
        json!(["a"]),
        json!([]),
        json!(1),
        json!(true),
    ] {
        let e = sync_accounts(&f, &params).unwrap_err();
        assert_eq!(error_id(&e), "members.no_parameters", "{params}");
    }
    assert_eq!(f.order_count(), 0);
    // an empty object and no body at all are no parameters
    sync_accounts(&f, &json!({})).unwrap();
    sync_accounts(&f, &Value::Null).unwrap();
}

#[test]
fn sync_accounts_lets_a_registrar_who_reads_no_room() {
    // the registrar reads no room, not even `members`; the question is whether they may create
    // departments there, which the kernel answers on a room the caller cannot read
    let f = tenant();
    assert!(f.caller_reads.is_empty());
    f.person("a", "Adams", true, true);
    let out = sync_accounts(&f, &json!({})).unwrap();
    assert_eq!(out["added"], json!(["a"]));
    assert_eq!(
        *f.asked.borrow(),
        vec![("r-members".to_string(), format!("create@{DEPARTMENT}"))],
        "one question, on the room, about creating departments"
    );
}

#[test]
fn two_members_in_one_order() {
    let f = tenant();
    f.person("a", "Adams", true, true);
    f.person("b", "Baker", true, true);
    f.in_one_order(|| {
        sync_members(&f, &member_hook("a", "create")).unwrap();
        sync_members(&f, &member_hook("b", "create")).unwrap();
    });
    assert_eq!(f.group_members(MEMBERS_GROUP), vec!["a", "b"]);
}

#[test]
fn sync_accounts_rebuilds_every_group() {
    let f = tenant();
    f.person("a", "Adams", true, true);
    f.person("b", "Baker", true, false);
    f.person("h", "Hill", false, true);
    f.department("d1", "Rowing", &["h", "b"]);
    department_room(&f, &hook("d1", "create")).unwrap();
    // a membership the hooks would not leave: someone who is not a head
    let g = f.group("members:department:d1").unwrap();
    let room = f.rooms_of(&g)[0].clone();
    f.w.borrow_mut()
        .apply(&json!([
            { "op": "create", "ref": "m", "room": room, "types": { GROUP_MEMBERSHIP: {} } },
            { "op": "link", "reference": "base:GroupMembership.group", "from": "m", "to": g },
            { "op": "link", "reference": "base:GroupMembership.member", "from": "m", "to": "a" },
        ]))
        .unwrap();

    let out = sync_accounts(&f, &json!({})).unwrap();
    assert_eq!(out["added"], json!(["a"]), "a joins the members' group");
    assert_eq!(
        out["removed"],
        json!(["a"]),
        "a leaves the department's group"
    );
    assert_eq!(out["withoutAccount"], json!(["b"]));
    assert_eq!(f.group_members(MEMBERS_GROUP), vec!["a"]);
    assert_eq!(f.group_members("members:department:d1"), vec!["h"]);

    let n = f.order_count();
    sync_accounts(&f, &json!({})).unwrap();
    assert_eq!(f.order_count(), n, "a second run writes nothing");
}

// --- upgrade

#[test]
fn upgrade_builds_everything_in_one_go() {
    let f = tenant();
    f.person("a", "Adams", true, true);
    f.person("b", "Baker", true, false);
    f.person("h", "Hill", true, true);
    f.department("d1", "Rowing", &["h"]);
    f.department("d2", "Sailing", &["h", "b"]);
    f.link("members:Member.departments", "a", "d1");

    let out = upgrade(
        &f,
        &json!({ "on": "upgrade", "module": "members", "from": "0.2.0", "to": "0.3.0" }),
    )
    .unwrap();
    assert_eq!(f.order_count(), 1, "one order call, no sections");
    for d in ["d1", "d2"] {
        let room = f.refs(d, "room");
        assert_eq!(room.len(), 1, "{d} has its room");
        let g = f.group(&department_group(d)).unwrap();
        assert_eq!(f.assignments(&g)[0].0, HEAD_PROFILE);
        assert_eq!(f.group_members(&department_group(d)), vec!["h"]);
    }
    assert_eq!(f.group_members(MEMBERS_GROUP), vec!["a", "h"]);
    assert_eq!(out["withoutAccount"], json!(["b"]));
    // the room and its end come in that same order
    let ops = ops_of(&f.last_order());
    assert_eq!(
        ops.iter()
            .filter(|o| o["reference"] == "members:Department.room")
            .count(),
        2
    );

    let out = upgrade(
        &f,
        &json!({ "on": "activate", "module": "members", "version": "0.3.0" }),
    )
    .unwrap();
    assert_eq!(f.order_count(), 1, "a second run writes nothing");
    assert_eq!(out["added"], json!([]));
}

#[test]
fn upgrade_refuses_a_direct_call() {
    let f = tenant();
    let e = upgrade(&f, &json!({})).unwrap_err();
    assert_eq!(error_id(&e), "members.hook_only");
    assert_eq!(f.order_count(), 0);
}

#[test]
fn upgrade_reads_departments_past_one_page() {
    let f = tenant();
    for i in 0..503 {
        f.department(&format!("d{i:03}"), &format!("Dept {i}"), &[]);
    }
    upgrade(&f, &json!({ "on": "upgrade" })).unwrap();
    assert_eq!(
        f.count(GROUP),
        504,
        "503 departments and the members' group"
    );
}
