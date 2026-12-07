//! The single source of truth: the live model and how the person is looking at it. Both
//! surfaces — the window and the agent's CLI — call [`AppState::handle`], which is why
//! they cannot drift.
//!
//! No platform code and no networking; the engine work is `session.rs`.

use crate::session::{self, Session, VIEWS};
use clappkit::{AgentRow, Emit};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Who drove a change. Only the person's edit signals — the agent already knows its own
/// writes, and echoing them back would wake it in a loop.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Actor {
    Person,
    Agent,
}

/// How the person is looking at the model. Theirs alone: the agent reads it in `status`.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub view: String,
    pub size: usize,
    pub part: Option<String>,
}

impl Default for Look {
    fn default() -> Look {
        Look { view: "iso".into(), size: 768, part: None }
    }
}

/// The last thing that happened to the model, for the window's status bar.
#[derive(Clone, Debug)]
struct Activity {
    by: Actor,
    what: String,
    ok: bool,
    line: String,
}

/// The largest frame the window may ask for, in device pixels. The renderer is CPU-only.
const MAX_FRAME: usize = 1600;
/// A JSON-RPC answer is one IPC frame (1 MiB); PNGs past this budget are left as files.
const MCP_BUDGET: usize = 900 * 1024;

#[derive(Default)]
pub struct AppState {
    session: Session,
    look: Look,
    last: Option<Activity>,
    /// The file the model was last opened from, if it was.
    file: Option<PathBuf>,
    last_agent: Option<String>,
    agents: Vec<AgentRow>,
}

impl AppState {
    pub fn new() -> AppState {
        AppState::default()
    }

    pub fn set_agents(&mut self, rows: Vec<AgentRow>) {
        self.agents = rows;
    }

    /// Apply one command envelope. Returns the caller's response and any signals to emit;
    /// the caller drains them outside the lock.
    pub fn handle(&mut self, req: &Value, caller: Option<String>) -> (Value, Vec<Emit>) {
        if caller.is_some() {
            self.last_agent = caller.clone();
        }
        let actor = if caller.is_some() { Actor::Agent } else { Actor::Person };
        let cwd = req.get("cwd").and_then(Value::as_str).map(PathBuf::from);

        match req.get("cmd").and_then(Value::as_str).unwrap_or("") {
            // The window's first look, before any push has arrived.
            "state" => (self.snapshot(), Vec::new()),
            "status" => (self.status(), Vec::new()),
            // One of sculta-mcp's four tools, as the agent's live verbs and the window's
            // Undo send it.
            "tool" => {
                let name = req.get("name").and_then(Value::as_str).unwrap_or("");
                let args = req.get("args").cloned().unwrap_or_else(|| json!({}));
                let out = self.session.tool(name, &args, cwd.as_deref());
                self.note(actor, name, &out);
                let emits = if session::MUTATING.contains(&name) && !out.is_error {
                    self.changed(actor, name, None)
                } else {
                    Vec::new()
                };
                (self.answer(&out), emits)
            }
            // A JSON-RPC request from `sculta mcp`, answered as sculta-mcp would answer it.
            "mcp" => {
                let request = req.get("request").cloned().unwrap_or(Value::Null);
                (self.mcp(&request, actor, cwd.as_deref()), Vec::new())
            }
            "load" => {
                let Some(path) = req.get("path").and_then(Value::as_str) else {
                    return (refused("load needs a path"), Vec::new());
                };
                let out = self.session.open(Path::new(path), cwd.as_deref());
                self.note(actor, "open", &out);
                let mut emits = Vec::new();
                if !out.is_error {
                    let full = match &cwd {
                        Some(dir) if Path::new(path).is_relative() => dir.join(path),
                        _ => PathBuf::from(path),
                    };
                    self.file = Some(full.clone());
                    self.look.part = None;
                    emits = self.changed(actor, "open", Some(&full));
                }
                (self.answer(&out), emits)
            }
            // The window's view controls. The person's choice; nobody is told.
            "look" => {
                if let Some(v) = req.get("view").and_then(Value::as_str) {
                    if !VIEWS.contains(&v) {
                        return (refused(&format!("unknown view {v} (one of {})", VIEWS.join(", "))), Vec::new());
                    }
                    self.look.view = v.into();
                }
                if let Some(n) = req.get("size").and_then(Value::as_u64) {
                    self.look.size = (n as usize).clamp(64, MAX_FRAME);
                }
                if let Some(p) = req.get("part") {
                    self.look.part = p.as_str().map(String::from);
                }
                (json!({ "ok": true }), Vec::new())
            }
            // The person's File ▸ Export.
            "save" => {
                let Some(path) = req.get("path").and_then(Value::as_str) else {
                    return (refused("save needs a path"), Vec::new());
                };
                match self.session.export_copy(Path::new(path)) {
                    Ok(text) => (json!({ "ok": true, "text": text }), Vec::new()),
                    Err(text) => (json!({ "ok": false, "error": text }), Vec::new()),
                }
            }
            other => (refused(&format!("unknown command: {other}")), Vec::new()),
        }
    }

    /// What a live verb prints: upstream's text and whether it was an error. The PNG blocks
    /// stay behind — the CLI wrote them to the paths it was given.
    fn answer(&self, out: &session::Outcome) -> Value {
        json!({ "ok": true, "isError": out.is_error, "text": out.text, "revision": self.session.revision() })
    }

    fn mcp(&mut self, request: &Value, actor: Actor, cwd: Option<&Path>) -> Value {
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        let method = request.get("method").and_then(Value::as_str).unwrap_or("");
        let result = match method {
            "tools/call" => {
                let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                let out = self.session.tool(name, &args, cwd);
                self.note(actor, name, &out);
                json!({ "content": fit(out.content), "isError": out.is_error })
            }
            m => match session::rpc_local(m) {
                Some(r) => r,
                None => {
                    return json!({ "jsonrpc": "2.0", "id": id,
                        "error": { "code": -32601, "message": format!("method not found: {m}") } })
                }
            },
        };
        json!({ "jsonrpc": "2.0", "id": id, "result": result })
    }

    fn note(&mut self, by: Actor, what: &str, out: &session::Outcome) {
        let line = out.text.lines().next().unwrap_or("").to_string();
        self.last = Some(Activity { by, what: what.into(), ok: !out.is_error, line });
        // A part the person was looking at may be gone now.
        if let Some(p) = &self.look.part {
            if !self.session.part_names().contains(p) {
                self.look.part = None;
            }
        }
    }

    /// A `context` signal, and only for the person's edit.
    fn changed(&self, actor: Actor, action: &str, file: Option<&Path>) -> Vec<Emit> {
        if actor == Actor::Agent {
            return Vec::new();
        }
        vec![Emit {
            id: "model.changed".into(),
            target: Vec::new(),
            payload: json!({
                "action": action,
                "file": file.map(|f| f.to_string_lossy().into_owned()),
                "revision": self.session.revision(),
                "parts": self.session.part_names(),
            }),
        }]
    }

    /// `sculta status`: the model and how the person is looking at it.
    pub fn status(&self) -> Value {
        json!({
            "ok": true,
            "sculta": session::SCULTA_VERSION,
            "model": self.session.summary(),
            "file": self.file.as_ref().map(|f| f.to_string_lossy().into_owned()),
            "view": self.look.view,
            "part": self.look.part,
        })
    }

    pub fn snapshot(&mut self) -> Value {
        let look = self.look.clone();
        let frame = self.session.frame(&look.view, look.size, look.part.as_deref());
        clappkit::snapshot::with_rev(json!({
            "ok": true,
            "model": self.session.summary(),
            "file": self.file.as_ref().map(|f| f.to_string_lossy().into_owned()),
            "view": look.view,
            "part": look.part,
            "frame": frame,
            "last": self.last.as_ref().map(|a| json!({
                "by": if a.by == Actor::Agent { "agent" } else { "person" },
                "what": a.what, "ok": a.ok, "line": a.line,
            })),
            "agents": self.agents.iter().map(|a| json!({
                "id": a.id, "name": a.name, "avatar": a.avatar,
            })).collect::<Vec<_>>(),
        }))
    }
}

fn refused(why: &str) -> Value {
    json!({ "ok": false, "error": why })
}

/// MCP content within one IPC frame: images go first when the budget runs out, with a line
/// saying so — the PNG is on disk at the path the call named.
fn fit(content: Vec<Value>) -> Vec<Value> {
    let size = |c: &[Value]| serde_json::to_vec(c).map(|v| v.len()).unwrap_or(0);
    if size(&content) <= MCP_BUDGET {
        return content;
    }
    let mut kept: Vec<Value> = content.into_iter().filter(|c| c["type"] != "image").collect();
    kept.push(json!({ "type": "text", "text": "NOTE: preview PNG left out of this reply (too large to send inline); it is on disk at the path you gave" }));
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(s: &mut AppState, name: &str, args: Value, caller: Option<&str>) -> (Value, Vec<Emit>) {
        s.handle(&json!({ "cmd": "tool", "name": name, "args": args }), caller.map(String::from))
    }

    /// The rule that keeps an agent from waking itself: only the person's edit signals.
    #[test]
    fn only_the_persons_edit_signals() {
        let mut s = AppState::new();
        let (_, e) = tool(&mut s, "eval", json!({ "code": "a = box(1, 1, 1)" }), Some("1001"));
        assert!(e.is_empty());
        let (_, e) = tool(&mut s, "tx", json!({ "action": "undo" }), None);
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].id, "model.changed");
        assert_eq!(e[0].payload["action"], json!("tx"));
    }

    #[test]
    fn reading_never_signals() {
        let mut s = AppState::new();
        tool(&mut s, "eval", json!({ "code": "a = box(1, 1, 1)" }), Some("1001"));
        assert!(tool(&mut s, "inspect", json!({}), None).1.is_empty());
        assert!(s.handle(&json!({ "cmd": "look", "view": "top" }), None).1.is_empty());
        assert!(s.handle(&json!({ "cmd": "status" }), None).1.is_empty());
    }

    #[test]
    fn a_failed_edit_does_not_signal() {
        let mut s = AppState::new();
        assert!(tool(&mut s, "eval", json!({ "code": "a = nosuchop()" }), None).1.is_empty());
    }

    #[test]
    fn the_agent_sees_what_the_person_looks_at() {
        let mut s = AppState::new();
        tool(&mut s, "eval", json!({ "code": "a = box(1, 1, 1)\nb = cyl(0.2, 2)" }), Some("1001"));
        s.handle(&json!({ "cmd": "look", "view": "front", "part": "b" }), None);
        let st = s.status();
        assert_eq!(st["view"], json!("front"));
        assert_eq!(st["part"], json!("b"));
        assert_eq!(st["model"]["parts"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn a_part_that_goes_away_stops_being_looked_at() {
        let mut s = AppState::new();
        tool(&mut s, "eval", json!({ "code": "a = box(1, 1, 1)" }), Some("1001"));
        tool(&mut s, "eval", json!({ "code": "b = box(1, 1, 1, at=(3,0,0))" }), Some("1001"));
        s.handle(&json!({ "cmd": "look", "part": "b" }), None);
        tool(&mut s, "tx", json!({ "action": "undo" }), Some("1001"));
        assert_eq!(s.status()["part"], Value::Null);
    }

    #[test]
    fn an_unknown_view_is_refused() {
        let mut s = AppState::new();
        assert_eq!(s.handle(&json!({ "cmd": "look", "view": "sideways" }), None).0["ok"], json!(false));
    }

    #[test]
    fn mcp_speaks_json_rpc_with_the_callers_id() {
        let mut s = AppState::new();
        let r = s.handle(&json!({ "cmd": "mcp", "request": { "jsonrpc": "2.0", "id": 7, "method": "tools/call",
            "params": { "name": "eval", "arguments": { "code": "a = box(1, 1, 1)" } } } }), Some("1001".into())).0;
        assert_eq!(r["id"], json!(7));
        assert_eq!(r["result"]["isError"], json!(false));
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().starts_with("OK"));
        let r = s.handle(&json!({ "cmd": "mcp", "request": { "jsonrpc": "2.0", "id": 8, "method": "nope" } }), None).0;
        assert_eq!(r["error"]["code"], json!(-32601));
    }

    #[test]
    fn an_oversized_reply_drops_its_images_not_its_text() {
        let big = "A".repeat(MCP_BUDGET + 10);
        let kept = fit(vec![json!({ "type": "text", "text": "OK" }), json!({ "type": "image", "data": big })]);
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0]["text"], json!("OK"));
        assert_eq!(kept[1]["type"], json!("text"));
    }

    #[test]
    fn an_unknown_command_is_refused_rather_than_ignored() {
        assert_eq!(AppState::new().handle(&json!({ "cmd": "fly" }), None).0["ok"], json!(false));
    }

    #[test]
    fn every_snapshot_is_newer_than_the_last() {
        let mut s = AppState::new();
        let a = s.snapshot()["rev"].as_i64().unwrap();
        assert!(s.snapshot()["rev"].as_i64().unwrap() > a);
    }
}
