//! The group of all members, the groups of departments when a person gets or loses an account,
//! the repair operation `syncAccounts` and the lifecycle hook `upgrade`.

use crate::structure::*;
use crate::*;

/// Is the person a member, and has it an account? `None` when the identity cannot read it.
fn member_and_account(host: &dyn Host, person: &str) -> Option<(Value, bool, bool)> {
    let view = host.get(person).ok()?;
    let member = part(&view, MEMBER).is_some();
    let account = part(&view, ACCOUNT).is_some();
    Some((view, member, account))
}

/// One person in the group of all members: in it exactly when it is a member with an account.
fn sync_person_in_members_group(
    host: &dyn Host,
    plan: &mut Plan,
    person: &str,
    member: bool,
    account: bool,
) -> Result<(), String> {
    let state = ensure_members_group(host, plan)?;
    let current: Vec<(String, String)> = state
        .members
        .iter()
        .filter(|(_, m)| m == person)
        .cloned()
        .collect();
    if member && !account {
        plan.outcome.without_account.push(person.to_string());
    }
    let desired = if member && account {
        vec![person.to_string()]
    } else {
        vec![]
    };
    sync_group(plan, &state, &current, &desired);
    Ok(())
}

/// Hook `after` on `create` and `delete` of `members:Member` (also `attach` and `detach`), as the
/// carrier: the person is in the group of all members exactly when it carries `members:Member` and
/// `base:PersonAccount`.
pub fn sync_members(host: &dyn Host, params: &Value) -> Result<Value, String> {
    let id = hook_id(params, "syncMembers")?;
    let sys = host.system()?;
    let mut plan = Plan::default();
    let (member, account) = match member_and_account(sys.as_ref(), id) {
        Some((_, m, a)) => (m, a),
        // deleted with the whole object: its memberships end with it; drop any left over
        None => (false, false),
    };
    sync_person_in_members_group(sys.as_ref(), &mut plan, id, member, account)?;
    Ok(plan.run(sys.as_ref())?.to_json())
}

/// Hook `after` on `create` and `delete` of `base:PersonAccount`, as the carrier: for this one
/// person, the group of all members if it is a member, and the groups of the departments it heads.
/// A person the carrier cannot read, or that is neither member nor head, is passed over.
pub fn sync_account(host: &dyn Host, params: &Value) -> Result<Value, String> {
    let id = hook_id(params, "syncAccount")?;
    let sys = host.system()?;
    let mut plan = Plan::default();
    let Some((view, member, account)) = member_and_account(sys.as_ref(), id) else {
        return Ok(plan.outcome.to_json());
    };
    if member {
        sync_person_in_members_group(sys.as_ref(), &mut plan, id, member, account)?;
    }
    for department in end_of(sys.as_ref(), &view, id, "headOfDepartments")? {
        sync_department(sys.as_ref(), &mut plan, &department)?;
    }
    Ok(plan.run(sys.as_ref())?.to_json())
}

/// Every group of the module to its target state: the group of all members, and for each
/// department its room, group, assignment and heads. Writes in one order call.
pub fn reconcile_all(host: &dyn Host) -> Result<Outcome, String> {
    let mut plan = Plan::default();
    let state = ensure_members_group(host, &mut plan)?;
    let persons = all_of(host, MEMBER)?;
    let (with, without) = with_account(host, &persons);
    plan.outcome.without_account.extend(without);
    let current = state.members.clone();
    sync_group(&mut plan, &state, &current, &with);
    for department in all_of(host, DEPARTMENT)? {
        sync_department(host, &mut plan, &department)?;
    }
    plan.run(host)
}

/// Operation `syncAccounts` (no parameters): rebuilds every group of the module, as the carrier.
/// A repair tool; the hooks keep the groups current. Only who may create departments in the room
/// `members` may call it. Answers `{added, removed, withoutAccount}`.
pub fn sync_accounts(host: &dyn Host, _params: &Value) -> Result<Value, String> {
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
