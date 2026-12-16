//! A member's own data, read through an operation instead of a right on the member's objects.

use crate::*;

fn not_a_member() -> String {
    error(
        "members.not_a_member",
        404,
        "you are not a member of the association",
        "Ask the registrar if you think you should be one.",
        json!({}),
    )
}

/// Operation `myMembership` (data source, no parameters): the caller's own member data, read as
/// the carrier `lookup`, which only reads. Only the caller's own person (`me`) is read; it takes no id, so nobody reads
/// another member's data through it. Writes nothing.
pub fn my_membership(host: &dyn Host, params: &Value) -> Result<Value, String> {
    if params.as_object().is_some_and(|p| !p.is_empty()) {
        return Err(error(
            "members.no_parameters",
            400,
            "the operation takes no parameters",
            "Call it without parameters; it answers with your own data.",
            json!({}),
        ));
    }
    let me = host.me();
    let sys = host.lookup()?;
    let Ok(view) = sys.get(&me) else {
        return Err(not_a_member());
    };
    let Some(m) = part(&view, MEMBER) else {
        return Err(not_a_member());
    };
    let empty = Map::new();
    let person = part(&view, PERSON).unwrap_or(&empty);

    let mut departments = vec![];
    for d in end_of(sys.as_ref(), &view, &me, "departments")? {
        if let Ok(dview) = sys.get(&d)
            && let Some(dep) = part(&dview, DEPARTMENT)
        {
            departments.push(text(dep, "name"));
        }
    }
    departments.sort_by(|a, b| a.as_str().cmp(&b.as_str()));

    let mut memberships = vec![];
    for ms in end_of(sys.as_ref(), &view, &me, "memberships")? {
        let Ok(mview) = sys.get(&ms) else {
            continue;
        };
        let Some(attrs) = part(&mview, MEMBERSHIP) else {
            continue;
        };
        let (mut fee_class, mut annual_fee) = (Value::Null, Value::Null);
        if let Some(fc) = first_end(&mview, "feeClass")
            && let Ok(fview) = sys.get(&fc)
            && let Some(f) = part(&fview, FEE_CLASS)
        {
            fee_class = text(f, "name");
            annual_fee = text(f, "annualFee");
        }
        memberships.push(json!({
            "entryDate": text(attrs, "entryDate"),
            "exitDate": text(attrs, "exitDate"),
            "feeClass": fee_class,
            "annualFee": annual_fee,
        }));
    }
    memberships.sort_by(|a, b| a["entryDate"].as_str().cmp(&b["entryDate"].as_str()));

    Ok(json!({
        "firstName": text(person, "firstName"),
        "lastName": text(person, "lastName"),
        "memberNumber": text(m, "memberNumber"),
        "salutation": text(m, "salutation"),
        "departments": departments,
        "memberships": memberships,
    }))
}
