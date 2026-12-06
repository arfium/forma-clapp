//! The single source of truth. Both surfaces — the window and the agent's CLI — call
//! these same methods, which is why they cannot drift.
//!
//! Pure state and logic: no I/O, no networking, no platform code. That is what makes the
//! rules testable, and the tests below are where they actually live.

use clappkit::{AgentRow, Emit};
use serde_json::{json, Value};

/// Who drove a change. Only a human's edit signals — the agent already knows its own
/// writes, and echoing them back would wake it in a loop.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Actor {
    Human,
    Agent,
}

#[derive(Default)]
pub struct AppState {
    message: String,
    count: i64,
    /// The agent's last `say` note, shown in the window.
    note: Option<String>,
    /// The id of the agent that last drove the CLI, so a signal can target it.
    last_agent: Option<String>,
    agents: Vec<AgentRow>,
}

impl AppState {
    pub fn new() -> AppState {
        AppState { message: "hello from forma".into(), ..AppState::default() }
    }

    pub fn set_agents(&mut self, rows: Vec<AgentRow>) {
        self.agents = rows;
    }

    /// Apply one command envelope. Returns the caller's response and any signals to emit;
    /// the caller drains them outside the lock.
    pub fn handle(&mut self, req: &Value, caller: Option<String>) -> (Value, Vec<Emit>) {
        let s = |k: &str| req.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        if caller.is_some() {
            self.last_agent = caller.clone();
        }
        let actor = if caller.is_some() { Actor::Agent } else { Actor::Human };

        match req.get("cmd").and_then(Value::as_str).unwrap_or("") {
            "state" => (self.snapshot(), Vec::new()),
            "set" => {
                self.message = s("text");
                (self.snapshot(), self.changed(actor))
            }
            "bump" => {
                let n = req.get("by").and_then(Value::as_i64).unwrap_or(1);
                self.count += n;
                (self.snapshot(), self.changed(actor))
            }
            "say" => {
                self.note = Some(s("text"));
                (self.snapshot(), Vec::new())
            }
            // The human's "wake agent" button: a `run` signal, declared as such in
            // clatch.json. Targeted at whoever last drove the CLI, or broadcast.
            "poke" => {
                let target = self.last_agent.clone().into_iter().collect();
                let emit = Emit { id: "poke".into(), target, payload: json!({}) };
                (self.snapshot(), vec![emit])
            }
            other => (json!({ "ok": false, "error": format!("unknown command: {other}") }), Vec::new()),
        }
    }

    /// A `context` signal, and only for a human's edit.
    fn changed(&self, actor: Actor) -> Vec<Emit> {
        if actor == Actor::Agent {
            return Vec::new();
        }
        vec![Emit {
            id: "changed".into(),
            target: Vec::new(),
            payload: json!({ "message": self.message, "count": self.count }),
        }]
    }

    pub fn snapshot(&self) -> Value {
        clappkit::snapshot::with_rev(json!({
            "ok": true,
            "message": self.message,
            "count": self.count,
            "note": self.note,
            "agents": self.agents.iter().map(|a| json!({
                "id": a.id, "name": a.name, "avatar": a.avatar,
            })).collect::<Vec<_>>(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cmd(v: Value, caller: Option<&str>) -> (Value, Vec<Emit>) {
        AppState::new().handle(&v, caller.map(String::from))
    }

    #[test]
    fn both_surfaces_reach_the_same_state() {
        let mut s = AppState::new();
        s.handle(&json!({ "cmd": "set", "text": "from the window" }), None);
        assert_eq!(s.snapshot()["message"], json!("from the window"));
        s.handle(&json!({ "cmd": "set", "text": "from the agent" }), Some("1001".into()));
        assert_eq!(s.snapshot()["message"], json!("from the agent"));
    }

    /// The rule that keeps an agent from waking itself: only a human's edit signals.
    #[test]
    fn only_a_human_edit_signals() {
        assert_eq!(cmd(json!({ "cmd": "set", "text": "x" }), None).1.len(), 1);
        assert!(cmd(json!({ "cmd": "set", "text": "x" }), Some("1001")).1.is_empty());
        assert!(cmd(json!({ "cmd": "bump", "by": 2 }), Some("1001")).1.is_empty());
    }

    #[test]
    fn poke_wakes_whoever_last_drove_the_cli() {
        let mut s = AppState::new();
        assert!(s.handle(&json!({ "cmd": "poke" }), None).1[0].target.is_empty(), "nobody yet: broadcast");
        s.handle(&json!({ "cmd": "state" }), Some("1001".into()));
        let e = s.handle(&json!({ "cmd": "poke" }), None).1;
        assert_eq!(e[0].target, vec!["1001".to_string()]);
        assert_eq!(e[0].id, "poke");
    }

    #[test]
    fn bump_adds_and_defaults_to_one() {
        let mut s = AppState::new();
        s.handle(&json!({ "cmd": "bump" }), None);
        s.handle(&json!({ "cmd": "bump", "by": 4 }), None);
        assert_eq!(s.snapshot()["count"], json!(5));
    }

    #[test]
    fn an_unknown_command_is_refused_rather_than_ignored() {
        assert_eq!(cmd(json!({ "cmd": "fly" }), None).0["ok"], json!(false));
    }

    #[test]
    fn every_snapshot_is_newer_than_the_last() {
        let s = AppState::new();
        let a = s.snapshot()["rev"].as_i64().unwrap();
        assert!(s.snapshot()["rev"].as_i64().unwrap() > a);
    }
}
