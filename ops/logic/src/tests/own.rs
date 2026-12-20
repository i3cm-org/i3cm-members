use super::*;
use crate::own::*;

/// A member `a` with two memberships and two departments, and a second member `b`.
fn club() -> Fake {
    let mut f = tenant();
    f.person("a", "Adams", true, true);
    f.person("b", "Baker", true, true);
    {
        let mut w = f.w.borrow_mut();
        w.put("fc1", "r-members", json!({ FEE_CLASS: { "name": "Adult", "annualFee": { "amount": "120.00", "currency": "EUR" }, "active": true } }));
        w.put("fc2", "r-members", json!({ FEE_CLASS: { "name": "Youth", "annualFee": { "amount": "40.00", "currency": "EUR" }, "active": true } }));
        w.put(
            "m2",
            "r-members",
            json!({ MEMBERSHIP: { "entryDate": "2024-01-01" } }),
        );
        w.put(
            "m1",
            "r-members",
            json!({ MEMBERSHIP: { "entryDate": "2019-04-01", "exitDate": "2023-12-31" } }),
        );
        w.put(
            "m3",
            "r-members",
            json!({ MEMBERSHIP: { "entryDate": "2020-01-01" } }),
        );
        w.link("members:Membership.member", "m2", "a");
        w.link("members:Membership.member", "m1", "a");
        w.link("members:Membership.member", "m3", "b");
        w.link("members:Membership.feeClass", "m2", "fc1");
        w.link("members:Membership.feeClass", "m1", "fc2");
        w.link("members:Membership.feeClass", "m3", "fc1");
        w.put(
            "d1",
            "r-members",
            json!({ DEPARTMENT: { "name": "Sailing" } }),
        );
        w.put(
            "d2",
            "r-members",
            json!({ DEPARTMENT: { "name": "Rowing" } }),
        );
        w.link("members:Member.departments", "a", "d1");
        w.link("members:Member.departments", "a", "d2");
        w.link("members:Member.departments", "b", "d1");
    }
    f.me = "a".into();
    f
}

#[test]
fn my_membership_answers_own_data() {
    let f = club();
    let out = my_membership(&f, &json!({})).unwrap();
    assert_eq!(out["lastName"], "Adams");
    assert_eq!(out["firstName"], "Alex");
    assert_eq!(out["memberNumber"], "M-a");
    assert_eq!(out["salutation"], "Dear Adams");
    assert_eq!(out["departments"], json!(["Rowing", "Sailing"]));
    assert_eq!(
        *f.carriers.borrow(),
        vec!["lookup".to_string()],
        "reads as the carrier that grants nothing"
    );
    assert_eq!(
        out["memberships"],
        json!([
            { "entryDate": "2019-04-01", "exitDate": "2023-12-31", "feeClass": "Youth", "annualFee": { "amount": "40.00", "currency": "EUR" } },
            { "entryDate": "2024-01-01", "exitDate": null, "feeClass": "Adult", "annualFee": { "amount": "120.00", "currency": "EUR" } },
        ])
    );
    assert!(
        !out.to_string().contains("Baker"),
        "nothing of another member"
    );
}

#[test]
fn my_membership_refuses_a_person_who_is_no_member() {
    let mut f = club();
    f.person("x", "Xu", false, true);
    f.me = "x".into();
    let e = my_membership(&f, &Value::Null).unwrap_err();
    assert_eq!(error_id(&e), "members.not_a_member");
    f.me = "unknown".into();
    let e = my_membership(&f, &json!({})).unwrap_err();
    assert_eq!(error_id(&e), "members.not_a_member");
}

#[test]
fn my_membership_takes_no_id() {
    let f = club();
    for params in [json!({ "id": "b" }), json!("b"), json!(["b"]), json!(0)] {
        let e = my_membership(&f, &params).unwrap_err();
        assert_eq!(error_id(&e), "members.no_parameters", "{params}");
    }
}

#[test]
fn my_membership_writes_nothing() {
    let mut f = club();
    my_membership(&f, &json!({})).unwrap();
    f.me = "x".into();
    let _ = my_membership(&f, &json!({}));
    assert_eq!(f.order_count(), 0);
}

#[test]
fn my_membership_reads_only_what_lookup_may_read() {
    let f = club();
    // a fee class outside the room `members` is beyond the rights of `lookup`
    f.w.borrow_mut().objs.get_mut("fc2").unwrap().rooms = vec!["r-board".into()];
    let out = my_membership(&f, &json!({})).unwrap();
    assert_eq!(out["memberships"][0]["feeClass"], Value::Null);
    assert_eq!(out["memberships"][1]["feeClass"], "Adult");
}
