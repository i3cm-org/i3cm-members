//! The members module's code as a WebAssembly component (world `i3cm:module`): dispatches
//! operations and hooks by name to `members-logic`, with the kernel's connection as host.

wit_bindgen::generate!({ path: "../wit", world: "module" });

use members_logic::Host;
use serde_json::{Value, json};

struct Members;

/// The kernel's connection of the call.
struct Kernel<'a>(&'a Connection);

fn parse(text: Result<String, String>) -> Result<Value, String> {
    serde_json::from_str(&text?).map_err(|e| e.to_string())
}

impl Host for Kernel<'_> {
    fn me(&self) -> String {
        self.0.me()
    }

    fn get(&self, id: &str) -> Result<Value, String> {
        parse(self.0.get(id))
    }

    fn ends(&self, id: &str, end: &str, offset: u32, limit: u32) -> Result<Vec<String>, String> {
        let v = parse(self.0.ends(id, end, offset, limit))?;
        Ok(v.as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default())
    }

    fn order(&self, ops: &Value) -> Result<Value, String> {
        parse(self.0.order(&ops.to_string()))
    }

    fn blockers(&self, ids: &[&str]) -> Result<Value, String> {
        parse(
            self.0
                .blockers(&ids.iter().map(|i| i.to_string()).collect::<Vec<_>>()),
        )
    }

    fn may(&self, id: &str, art: &str) -> Result<bool, String> {
        // no fallback: the code asks `create@…` only on rooms, where the fallback does not count
        self.0.may(id, art, None)
    }

    fn query(&self, t: &str, filter: &Value) -> Result<Value, String> {
        parse(self.0.query(t, &filter.to_string()))
    }

    fn rooms(&self) -> Result<Value, String> {
        parse(self.0.rooms())
    }

    fn system(&self) -> Result<Box<dyn Host + '_>, String> {
        Ok(Box::new(System(self.0.impersonate("system")?)))
    }

    fn lookup(&self) -> Result<Box<dyn Host + '_>, String> {
        Ok(Box::new(System(self.0.impersonate("lookup")?)))
    }
}

/// The kernel's connection acting as a carrier of the module.
struct System(Connection);

impl Host for System {
    fn me(&self) -> String {
        self.0.me()
    }
    fn blockers(&self, ids: &[&str]) -> Result<Value, String> {
        Kernel(&self.0).blockers(ids)
    }
    fn get(&self, id: &str) -> Result<Value, String> {
        Kernel(&self.0).get(id)
    }
    fn ends(&self, id: &str, end: &str, offset: u32, limit: u32) -> Result<Vec<String>, String> {
        Kernel(&self.0).ends(id, end, offset, limit)
    }
    fn order(&self, ops: &Value) -> Result<Value, String> {
        Kernel(&self.0).order(ops)
    }
    fn may(&self, id: &str, art: &str) -> Result<bool, String> {
        Kernel(&self.0).may(id, art)
    }
    fn query(&self, t: &str, filter: &Value) -> Result<Value, String> {
        Kernel(&self.0).query(t, filter)
    }
    fn rooms(&self) -> Result<Value, String> {
        Kernel(&self.0).rooms()
    }
    fn system(&self) -> Result<Box<dyn Host + '_>, String> {
        Ok(Box::new(Kernel(&self.0)))
    }
    fn lookup(&self) -> Result<Box<dyn Host + '_>, String> {
        Ok(Box::new(System(self.0.impersonate("lookup")?)))
    }
}

impl Guest for Members {
    fn run(conn: &Connection, op: String, params: String) -> Result<String, String> {
        let params: Value = serde_json::from_str(&params).unwrap_or(Value::Null);
        let host = Kernel(conn);
        let out = match op.as_str() {
            "departmentRoom" => members_logic::departments::department_room(&host, &params),
            "syncHeads" => members_logic::departments::sync_heads(&host, &params),
            "closeDepartment" => members_logic::departments::close_department(&host, &params),
            "guardPerson" => members_logic::members::guard_person(&host, &params),
            "syncMembers" => members_logic::members::sync_members(&host, &params),
            "syncAccount" => members_logic::members::sync_account(&host, &params),
            "syncAccounts" => members_logic::members::sync_accounts(&host, &params),
            "myMembership" => members_logic::own::my_membership(&host, &params),
            "upgrade" => members_logic::members::upgrade(&host, &params),
            other => Err(members_logic::error(
                "members.unknown_operation",
                404,
                "no such operation",
                "See the operations in the module's README.",
                json!({ "op": other }),
            )),
        };
        out.map(|v| v.to_string())
    }
}

export!(Members);
