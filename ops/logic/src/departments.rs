//! Hooks on departments: the room, group and assignment of a department, its heads in the group,
//! and closing all of it when the department is deleted.

use crate::structure::*;
use crate::*;

/// Hook `after` on `create` of a department, as the carrier: creates the room below
/// `members/departments` and links it in the same order, creates the group in the room and
/// assigns `department-head` to it there, and puts the heads with an account into the group.
pub fn department_room(host: &dyn Host, params: &Value) -> Result<Value, String> {
    let id = hook_id(params, "departmentRoom")?;
    let sys = host.system()?;
    let mut plan = Plan::default();
    sync_department(sys.as_ref(), &mut plan, id)?;
    Ok(plan.run(sys.as_ref())?.to_json())
}

/// Hook `after` on `link` and `unlink` at the end `heads`, as the carrier: the group of the
/// department holds exactly its heads with an account. Creates the room and group as well when
/// they are missing, so it does not matter whether it runs before or after `departmentRoom`.
pub fn sync_heads(host: &dyn Host, params: &Value) -> Result<Value, String> {
    let id = hook_id(params, "syncHeads")?;
    let sys = host.system()?;
    let mut plan = Plan::default();
    sync_department(sys.as_ref(), &mut plan, id)?;
    Ok(plan.run(sys.as_ref())?.to_json())
}

/// Filter hook on `leave` of `@anyDepartment`, which a department leaves only when it is deleted;
/// runs after the delete, as the carrier. Finds the group by the department's id in its name and
/// the room as the room the group lies in; deletes the group (its memberships and its assignment
/// end with it), then the room. Without a group it takes the room from the deleted department's
/// end `room` in `old`. Only a room directly below `members/departments` is deleted.
pub fn close_department(host: &dyn Host, params: &Value) -> Result<Value, String> {
    let id = hook_id(params, "closeDepartment")?;
    if params.get("deleted").and_then(Value::as_bool) != Some(true) {
        return Ok(json!({ "closed": false, "group": null, "room": null }));
    }
    let sys = host.system()?;
    // members stay without the department; the deleted object's links do not end by themselves
    release(sys.as_ref(), id)?;
    let mut ops = vec![];
    let group = find_group(sys.as_ref(), &department_group(id))?;
    let room = match &group {
        Some(group) => {
            ops.push(json!({ "op": "delete", "id": group }));
            sys.get(group)?["rooms"]
                .as_array()
                .and_then(|r| r.first())
                .and_then(Value::as_str)
                .map(String::from)
        }
        None => first_end(&params["old"], "room"),
    };
    let mut deleted_room = Value::Null;
    if let Some(room) = room {
        let parent = room_id(sys.as_ref(), DEPARTMENTS_ROOM)?;
        if let Ok(rview) = sys.get(&room)
            && first_end(&rview, "parent").as_deref() == Some(parent.as_str())
        {
            ops.push(json!({ "op": "delete", "id": room }));
            deleted_room = json!(room);
        }
    }
    if !ops.is_empty() {
        sys.order(&Value::Array(ops))?;
    }
    Ok(
        json!({ "closed": group.is_some() || !deleted_room.is_null(), "group": group, "room": deleted_room }),
    )
}
