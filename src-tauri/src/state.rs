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

/// The last thing that happened to the model, for the window's status bar: a sentence for
/// the person, and upstream's own first line kept for whoever hovers over it.
#[derive(Clone, Debug)]
struct Activity {
    by: Actor,
    /// The agent's id, to name it once Clatch has said who it is.
    agent: Option<String>,
    what: String,
    ok: bool,
    said: Said,
    line: String,
}

/// What the status bar says. `Did` follows a subject ("You", "Claude"); `Plain` stands alone.
#[derive(Clone, Debug, PartialEq)]
enum Said {
    Did(String),
    Plain(String),
}

/// The largest frame the window may ask for, in device pixels — upstream's own ceiling.
const MAX_FRAME: usize = 2048;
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
                let before = self.session.part_names();
                let out = self.session.tool(name, &args, cwd.as_deref());
                self.note(actor, &caller, name, &args, &before, &out);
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
                (self.mcp(&request, actor, &caller, cwd.as_deref()), Vec::new())
            }
            "load" => {
                let Some(path) = req.get("path").and_then(Value::as_str) else {
                    return (refused("load needs a path"), Vec::new());
                };
                let before = self.session.part_names();
                let out = self.session.open(Path::new(path), cwd.as_deref());
                self.note(actor, &caller, "open", &json!({ "path": path }), &before, &out);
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
                let parts = self.session.part_names();
                let args = json!({ "paths": [path] });
                match self.session.export_copy(Path::new(path)) {
                    Ok(text) => {
                        let out = session::Outcome::ok(text.clone());
                        self.note(Actor::Person, &None, "save", &args, &parts, &out);
                        (json!({ "ok": true, "text": text }), Vec::new())
                    }
                    Err(text) => {
                        let out = session::Outcome::err(text.clone());
                        self.note(Actor::Person, &None, "save", &args, &parts, &out);
                        (json!({ "ok": false, "error": text }), Vec::new())
                    }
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

    fn mcp(&mut self, request: &Value, actor: Actor, caller: &Option<String>, cwd: Option<&Path>) -> Value {
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        let method = request.get("method").and_then(Value::as_str).unwrap_or("");
        let result = match method {
            "tools/call" => {
                let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                let before = self.session.part_names();
                let out = self.session.tool(name, &args, cwd);
                self.note(actor, caller, name, &args, &before, &out);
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

    fn note(&mut self, by: Actor, agent: &Option<String>, what: &str, args: &Value, before: &[String], out: &session::Outcome) {
        let line = out.text.lines().next().unwrap_or("").to_string();
        let said = said(what, !out.is_error, args, before, &self.session.part_names());
        self.last = Some(Activity { by, agent: agent.clone(), what: what.into(), ok: !out.is_error, said, line });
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
            "frames": frame.unwrap_or_else(|| json!([])),
            "last": self.last.as_ref().map(|a| json!({
                "by": if a.by == Actor::Agent { "agent" } else { "person" },
                "what": a.what, "ok": a.ok, "line": a.line,
                "sentence": self.sentence(a),
            })),
            "agents": self.agents.iter().map(|a| json!({
                "id": a.id, "name": a.name, "avatar": a.avatar,
            })).collect::<Vec<_>>(),
        }))
    }
}

impl AppState {
    /// The status bar's sentence, with the agent named the way Clatch names it.
    fn sentence(&self, a: &Activity) -> String {
        match &a.said {
            Said::Plain(s) => s.clone(),
            Said::Did(s) => {
                let who = match a.by {
                    Actor::Person => "You".to_string(),
                    Actor::Agent => a
                        .agent
                        .as_ref()
                        .and_then(|id| self.agents.iter().find(|r| &r.id == id))
                        .map(|r| r.name.clone())
                        .filter(|n| !n.trim().is_empty())
                        .unwrap_or_else(|| "Your agent".into()),
                };
                format!("{who} {s}.")
            }
        }
    }
}

/// What happened, in words a person reads at a glance. Upstream's line says it for the
/// agent; this says it for the person watching the window.
fn said(what: &str, ok: bool, args: &Value, before: &[String], after: &[String]) -> Said {
    let quote = |n: &str| format!("\u{201c}{n}\u{201d}");
    let files = |key: &str| -> Vec<String> {
        let names = match args.get(key) {
            Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).map(String::from).collect(),
            Some(Value::String(s)) => vec![s.clone()],
            _ => Vec::new(),
        };
        names.iter().map(|p| Path::new(p).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| p.clone())).collect()
    };
    let list = |names: &[String]| match names {
        [] => "a file".to_string(),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        more => format!("{} files", more.len()),
    };
    let parts = |n: usize| if n == 1 { "1 part".to_string() } else { format!("{n} parts") };
    let tag = args.get("tag").and_then(Value::as_str);
    match (what, ok) {
        ("eval", true) => {
            let added: Vec<&String> = after.iter().filter(|p| !before.contains(p)).collect();
            let removed: Vec<&String> = before.iter().filter(|p| !after.contains(p)).collect();
            Said::Did(match (added.as_slice(), removed.as_slice()) {
                ([], []) => "changed the model".into(),
                ([one], []) => format!("added {}", quote(one)),
                (a, []) => format!("added {}", parts(a.len())),
                ([], [one]) => format!("removed {}", quote(one)),
                ([], r) => format!("removed {}", parts(r.len())),
                _ => "reshaped the model".into(),
            })
        }
        ("eval", false) => Said::Plain("The last change didn\u{2019}t work, so the model was left as it was.".into()),
        ("tx", true) => Said::Did(match args.get("action").and_then(Value::as_str).unwrap_or("") {
            "undo" => "undid the last change".into(),
            "rollback" => match tag {
                Some(t) => format!("went back to {}", quote(t)),
                None => "went back to the last checkpoint".into(),
            },
            "checkpoint" => match tag {
                Some(t) => format!("saved this version as {}", quote(t)),
                None => "saved this version as a checkpoint".into(),
            },
            "reset" => "cleared the model".into(),
            _ => "changed the model".into(),
        }),
        ("tx", false) => Said::Plain(match args.get("action").and_then(Value::as_str) {
            Some("undo") => "There is nothing to undo.".into(),
            Some("rollback") => "There is no checkpoint to go back to.".into(),
            _ => "That step didn\u{2019}t work; the model is unchanged.".into(),
        }),
        ("export" | "save", true) => Said::Did(format!("saved the model as {}", list(&files("paths")))),
        ("export" | "save", false) => Said::Plain(format!("Saving {} didn\u{2019}t work.", list(&files("paths")))),
        ("inspect", true) => Said::Did("checked the model".into()),
        ("inspect", false) => Said::Plain("Checking the model didn\u{2019}t work.".into()),
        ("open", true) => Said::Did(format!("opened {}", list(&files("path")))),
        ("open", false) => Said::Plain(format!(
            "{} couldn\u{2019}t be opened. Sculta opens .sculta, .step, .stp, .glb, .obj and .stl files.",
            list(&files("path"))
        )),
        (_, true) => Said::Did("changed the model".into()),
        (_, false) => Said::Plain("That didn\u{2019}t work; the model is unchanged.".into()),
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
    fn the_status_bar_says_what_happened_in_words() {
        let mut s = AppState::new();
        let line = |s: &mut AppState| s.snapshot()["last"]["sentence"].as_str().unwrap_or("").to_string();
        tool(&mut s, "eval", json!({ "code": "bracket = box(1, 1, 1)" }), Some("1001"));
        assert_eq!(line(&mut s), "Your agent added \u{201c}bracket\u{201d}.");
        s.set_agents(vec![AgentRow { id: "1001".into(), name: "Claude".into(), backend: None, model: None, avatar: None }]);
        assert_eq!(line(&mut s), "Claude added \u{201c}bracket\u{201d}.");
        tool(&mut s, "eval", json!({ "code": "a = box(1, 1, 1, at=(3, 0, 0))\nb = box(1, 1, 1, at=(6, 0, 0))" }), Some("1001"));
        assert_eq!(line(&mut s), "Claude added 2 parts.");
        tool(&mut s, "eval", json!({ "code": "c = nosuchop()" }), Some("1001"));
        assert_eq!(line(&mut s), "The last change didn\u{2019}t work, so the model was left as it was.");
        tool(&mut s, "tx", json!({ "action": "undo" }), None);
        assert_eq!(line(&mut s), "You undid the last change.");
        tool(&mut s, "export", json!({ "paths": ["/tmp/x/part.step"] }), Some("1001"));
        assert!(line(&mut s).starts_with("Claude saved the model as part.step") || line(&mut s).starts_with("Saving part.step"));
        // Upstream's own line stays, for hovering.
        assert!(!s.snapshot()["last"]["line"].as_str().unwrap_or("").is_empty());
    }

    #[test]
    fn the_window_gets_pictures_not_a_studio_square() {
        let mut s = AppState::new();
        assert_eq!(s.snapshot()["frames"], json!([]));
        tool(&mut s, "eval", json!({ "code": "a = box(1, 1, 1)" }), Some("1001"));
        assert_eq!(s.snapshot()["frames"].as_array().map(Vec::len), Some(1));
        s.handle(&json!({ "cmd": "look", "view": "quad" }), None);
        let frames = s.snapshot()["frames"].clone();
        let captions: Vec<&str> = frames.as_array().unwrap().iter().filter_map(|f| f["caption"].as_str()).collect();
        assert_eq!(captions, ["Front", "Right", "Top", "Iso"]);
    }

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
