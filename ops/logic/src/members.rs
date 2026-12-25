//! The group of all members, the groups of departments when a person gets or loses an account,
//! the repair operation `syncAccounts` and the lifecycle hook `upgrade`.

use crate::structure::*;
use crate::*;

/// The person's view, whether it is a member and whether it has an account. `None` when the
/// identity cannot read it (or it is gone).
fn member_and_account(
    host: &dyn Host,
    person: &str,
) -> Result<Option<(Value, bool, bool)>, String> {
    let view = match host.get(person) {
        Ok(v) => v,
        Err(e) if is_not_found(&e) => return Ok(None),
        Err(e) => return Err(e),
    };
    let member = part(&view, MEMBER).is_some();
    let account = part(&view, ACCOUNT).is_some();
    Ok(Some((view, member, account)))
}

/// Hook `before` on `delete` of `members:Member`, as the caller: who may delete the member part may not
/// for that reason delete the whole person with its account and the parts of other modules. Taking the
/// part off (`detach`) is left to the kernel's rights; anything else needs `delete` on `base:Person`.
pub fn guard_person(host: &dyn Host, params: &Value) -> Result<Value, String> {
    let id = hook_id(params, "guardPerson")?;
    if params["op"]["op"] == "detach" || host.may(id, &format!("delete@{PERSON}"))? {
        return Ok(json!({}));
    }
    Err(error(
        "members.person_stays",
        409,
        "deleting a member's person needs the right to delete persons",
        "To end the membership in the association, take the member part off the person.",
        json!({ "id": id }),
    ))
}

/// Hook `after` on `create` and `delete` of `members:Member` (also `attach` and `detach`), as the
/// carrier: the person is in the group of all members exactly when it carries `members:Member` and
/// `base:PersonAccount`. Reads only the person's own group memberships. When the whole person was
/// deleted, its group memberships ended with it, and it is taken out of its departments.
pub fn sync_members(host: &dyn Host, params: &Value) -> Result<Value, String> {
    let id = hook_id(params, "syncMembers")?;
    let sys = host.system()?;
    let mut plan = Plan::default();
    let Some((view, member, account)) = member_and_account(sys.as_ref(), id)? else {
        // a detached part leaves a person the carrier cannot read: nothing to release
        if params["on"] == "delete" && params["op"]["op"] != "detach" {
            release(sys.as_ref(), id)?;
        }
        return Ok(plan.outcome.to_json());
    };
    if member && !account {
        plan.outcome.without(id);
    }
    let own = person_memberships(sys.as_ref(), &view, id)?;
    let state = ensure_members_group(sys.as_ref(), &mut plan)?;
    sync_person(sys.as_ref(), &mut plan, &state, &own, id, member && account)?;
    Ok(plan.run(sys.as_ref())?.to_json())
}

/// Hook `after` on `create` and `delete` of `base:PersonAccount`, as the carrier: for this one
/// person, the group of all members, and the groups of the departments it heads. Reads only the
/// person's own group memberships while it has an account; without one the person has no end
/// `groupMemberships` any more, and its memberships are found from the groups (see
/// [`memberships_in`]). A person the carrier cannot read, or that is neither member nor head, is
/// passed over.
pub fn sync_account(host: &dyn Host, params: &Value) -> Result<Value, String> {
    let id = hook_id(params, "syncAccount")?;
    let sys = host.system()?;
    let mut plan = Plan::default();
    let Some((view, member, account)) = member_and_account(sys.as_ref(), id)? else {
        return Ok(plan.outcome.to_json());
    };
    let heads_of = end_of(sys.as_ref(), &view, id, "headOfDepartments")?;
    if (member || !heads_of.is_empty()) && !account {
        plan.outcome.without(id);
    }
    let own = person_memberships(sys.as_ref(), &view, id)?;
    if member || !own.is_empty() {
        let state = ensure_members_group(sys.as_ref(), &mut plan)?;
        let own = if account {
            own.clone()
        } else {
            memberships_in(sys.as_ref(), &state, id)?
        };
        sync_person(sys.as_ref(), &mut plan, &state, &own, id, member && account)?;
    }
    for department in heads_of {
        if let Some((_, state)) = ensure_department(sys.as_ref(), &mut plan, &department)? {
            let own = if account {
                own.clone()
            } else {
                memberships_in(sys.as_ref(), &state, id)?
            };
            sync_person(sys.as_ref(), &mut plan, &state, &own, id, account)?;
        }
    }
    Ok(plan.run(sys.as_ref())?.to_json())
}

/// Every group of the module to its target state: the group of all members, and for each
/// department its room, group, assignment and heads. Writes in one order call.
///
/// Cost: one read per member, per department, per head and per group membership, besides two
/// queries per group. All of it must fit the kernel's deadline of 10 s for one order.
pub fn reconcile_all(host: &dyn Host) -> Result<Outcome, String> {
    let mut plan = Plan::default();
    let state = ensure_members_group(host, &mut plan)?;
    let persons = all_of(host, MEMBER)?;
    let with = with_account(host, &mut plan, &persons)?;
    let current = state.members(host, &mut plan)?;
    sync_group(host, &mut plan, &state, &current, &with)?;
    for department in all_of(host, DEPARTMENT)? {
        sync_department(host, &mut plan, &department)?;
    }
    plan.run(host)
}

/// Operation `syncAccounts` (no parameters): rebuilds every group of the module, as the carrier.
/// A repair tool; the hooks keep the groups current. Only who may create departments in the room
/// `members` may call it; the registrar may, though they cannot read the room itself. Answers
/// `{added, removed, withoutAccount, unreadable}`. Parameters are refused
/// (`members.no_parameters`), as `myMembership` refuses them.
pub fn sync_accounts(host: &dyn Host, params: &Value) -> Result<Value, String> {
    no_parameters(
        params,
        "Call it without parameters; it rebuilds every group.",
    )?;
    let room = room_id(host, MEMBERS_ROOM)?;
    if !host.may(&room, &format!("create@{DEPARTMENT}"))? {
        return Err(error(
            "members.not_allowed",
            422,
            "only who maintains the departments may rebuild the groups",
            "Ask the registrar of the association.",
            json!({}),
        ));
    }
    let sys = host.system()?;
    Ok(reconcile_all(sys.as_ref())?.to_json())
}

/// Lifecycle hook on `activate` and `upgrade`, run by the kernel as the carrier: builds what
/// `reconcile_all` builds, in one go per tenant. A second run writes nothing.
pub fn upgrade(host: &dyn Host, params: &Value) -> Result<Value, String> {
    hook_event(params, "upgrade")?;
    Ok(reconcile_all(host)?.to_json())
}
