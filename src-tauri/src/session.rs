//! The live model: one Sculta session, the one the window shows and the agent's live verbs
//! drive. Its four tools are sculta-mcp's own handler, compiled in from
//! `sculta/crates/sculta-mcp/src/main.rs` (see build.rs), so `apply`, `inspect`, `tx` and
//! `export` answer exactly what Sculta's MCP server answers, byte for byte.
//!
//! Pure engine work and no I/O of its own beyond what a tool does (exporting is writing).

use crate::stage;
use sculta_core::Scene;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// sculta-mcp's `main.rs`, in a module of its own. Its items stay private to it; the three
/// `pub(crate)` functions at the bottom are the seam, and they can see the private
/// handler because they live in the same module.
#[allow(dead_code, unused_imports, clippy::all)]
mod upstream {
    include!(concat!(env!("OUT_DIR"), "/sculta_mcp.rs"));

    /// One tool call, isolated from panics the way upstream's server isolates it.
    pub(crate) fn call(scene: &mut Scene, name: &str, args: &Value) -> super::Outcome {
        let res = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle_tool_call(scene, name, args))) {
            Ok(res) => res,
            Err(payload) => {
                let msg = payload
                    .downcast_ref::<&str>()
                    .copied()
                    .or_else(|| payload.downcast_ref::<String>().map(|s| s.as_str()))
                    .unwrap_or("internal panic");
                ToolCallResult::err(format!("ERR: internal panic in tool '{name}': {msg}"))
            }
        };
        let text = res.text.clone();
        let is_error = res.is_error;
        let (content, _) = tool_call_content(res);
        super::Outcome { text, is_error, content }
    }

    pub(crate) fn schema() -> Value {
        tools_schema()
    }

    pub(crate) fn b64(bytes: &[u8]) -> String {
        base64_encode(bytes)
    }
}

/// The engine's version (sculta/Cargo.toml), not this app's.
pub const SCULTA_VERSION: &str = env!("SCULTA_VERSION");

/// The tools that change the model. `inspect` never does; `export` only marks it synced.
pub const MUTATING: [&str; 2] = ["eval", "tx"];

/// Views the studio renderer knows (sculta-core render.rs).
pub const VIEWS: [&str; 7] = ["quad", "iso", "front", "back", "right", "left", "top"];

/// What one call produced: upstream's text, its error flag, and the MCP `content` blocks
/// (the text plus any PNG it rendered, base64).
pub struct Outcome {
    pub text: String,
    pub is_error: bool,
    pub content: Vec<Value>,
}

impl Outcome {
    pub(crate) fn ok(text: String) -> Outcome {
        Outcome { content: vec![json!({ "type": "text", "text": text })], text, is_error: false }
    }
    pub(crate) fn err(text: String) -> Outcome {
        Outcome { content: vec![json!({ "type": "text", "text": text })], text, is_error: true }
    }
}

/// The window's last frame, kept until the model or the way it is looked at changes.
struct Frame {
    key: (u64, String, usize, Option<String>),
    pictures: Option<Value>,
}

/// The four-view sheet's views, in upstream's order, as the window captions them.
const QUAD_CAPTIONS: [&str; 4] = ["Front", "Right", "Top", "Iso"];

pub struct Session {
    scene: Scene,
    /// Bumped by everything that can change the geometry, so a frame is never stale. The
    /// scene's own revision is not enough: `undo` and `rollback` bring an older one back.
    generation: u64,
    frame: Option<Frame>,
}

impl Default for Session {
    fn default() -> Self {
        Session::new()
    }
}

impl Session {
    pub fn new() -> Session {
        Session { scene: Scene::new(), generation: 0, frame: None }
    }

    /// One MCP tool — `eval`, `inspect`, `tx` or `export` — with relative paths (in `out`,
    /// in `paths`, and in the script's own `import(...)`) read from `cwd`: the caller's
    /// working directory, as they would be for `sculta eval` run in that shell.
    pub fn tool(&mut self, name: &str, args: &Value, cwd: Option<&Path>) -> Outcome {
        let out = in_dir(cwd, || upstream::call(&mut self.scene, name, args));
        if MUTATING.contains(&name) {
            self.generation += 1;
        }
        out
    }

    /// Replace the live model with a file: a Sculta-Pipe script is evaluated in a fresh
    /// session by the same `eval` the agent uses; a mesh or STEP file is imported with
    /// sculta-cad's loader. The old model stays if the new one fails.
    pub fn open(&mut self, path: &Path, cwd: Option<&Path>) -> Outcome {
        let path = match cwd {
            Some(dir) if path.is_relative() => dir.join(path),
            _ => path.to_path_buf(),
        };
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let mut fresh = Scene::new();
        let outcome = if ext == "sculta" {
            let code = match std::fs::read_to_string(&path) {
                Ok(c) => c,
                Err(e) => return Outcome::err(format!("ERR: cannot read '{}': {e}", path.display())),
            };
            let dir = path.parent().map(Path::to_path_buf);
            in_dir(cwd.or(dir.as_deref()), || upstream::call(&mut fresh, "eval", &json!({ "code": code })))
        } else if ["step", "stp", "glb", "obj", "stl"].contains(&ext.as_str()) {
            match sculta_cad::load_cad_path(&path) {
                Ok(sculta_cad::LoadedCadInput::Scene(s)) => fresh = s,
                Ok(sculta_cad::LoadedCadInput::Mesh(mesh)) => {
                    if let Err(e) = fresh.set_part(part_name(&path), mesh) {
                        return Outcome::err(format!("ERR: {e}"));
                    }
                }
                Err(e) => return Outcome::err(format!("ERR: {e}")),
            }
            Outcome::ok(fresh.observe(0.0, None).text)
        } else {
            return Outcome::err(format!(
                "ERR: '{}' is not a model Sculta opens (.sculta, .step, .stp, .glb, .obj, .stl)",
                path.display()
            ));
        };
        if !outcome.is_error {
            self.scene = fresh;
            self.generation += 1;
        }
        outcome
    }

    pub fn revision(&self) -> u64 {
        self.scene.revision()
    }

    pub fn part_names(&self) -> Vec<String> {
        self.scene.part_names()
    }

    /// What the window lists and `status` prints: every part's invariants, the unit, the
    /// revision, and upstream's own render/export staleness line.
    pub fn summary(&self) -> Value {
        let parts: Vec<Value> = self
            .scene
            .part_names()
            .into_iter()
            .filter_map(|name| {
                let inv = self.scene.get_invariants(&name).ok()?;
                Some(json!({
                    "name": name,
                    "verts": inv.verts,
                    "faces": inv.faces,
                    "watertight": inv.watertight,
                    "nonManifold": inv.non_manifold_edges,
                    "genus": inv.genus,
                    "volume": inv.volume,
                    "size": inv.size,
                }))
            })
            .collect();
        json!({
            "revision": self.scene.revision(),
            "unit": self.scene.unit.symbol(),
            "parts": parts,
            "sync": self.scene.sync_status(false),
        })
    }

    /// Upstream's studio render of the model, or of one part, as PNG bytes; None when
    /// there is nothing to draw. It is drawn from `&Scene`: nothing is marked rendered, so
    /// the agent's `sync:` line still tells the truth about the files IT wrote.
    pub fn render(&self, view: &str, size: usize, part: Option<&str>) -> Option<Vec<u8>> {
        if self.scene.part_names().is_empty() {
            return None;
        }
        match part {
            Some(p) => self.scene.render_preview_view_bytes(Some(p), size, view).ok(),
            None => self.scene.render_preview_scene_view_bytes(size, view).ok(),
        }
    }

    /// What the window shows: the render without its studio (stage.rs), as
    /// `[{caption, png}]` — one picture, or four captioned ones for the four-view sheet.
    pub fn frame(&mut self, view: &str, size: usize, part: Option<&str>) -> Option<Value> {
        let key = (self.generation, view.to_string(), size, part.map(String::from));
        if let Some(f) = &self.frame {
            if f.key == key {
                return f.pictures.clone();
            }
        }
        let quad = view == "quad";
        let pictures = self.render(view, size, part).and_then(|bytes| stage::pictures(&bytes, quad).ok()).map(|pics| {
            Value::Array(
                pics.iter()
                    .enumerate()
                    .map(|(i, p)| {
                        json!({
                            "caption": if quad { Some(QUAD_CAPTIONS[i]) } else { None },
                            "png": upstream::b64(&p.png),
                        })
                    })
                    .collect(),
            )
        });
        self.frame = Some(Frame { key, pictures: pictures.clone() });
        pictures
    }

    /// The person's File ▸ Export: the whole model to `path`, by extension, from a copy —
    /// the agent's `sync:` line is about the agent's own exports, not this one.
    pub fn export_copy(&self, path: &Path) -> Result<String, String> {
        let mut copy = self.scene.clone();
        let args = json!({ "paths": [path.to_string_lossy()], "scene": true, "view": "iso", "size": 1024 });
        let out = upstream::call(&mut copy, "export", &args);
        if out.is_error {
            Err(out.text)
        } else {
            Ok(out.text)
        }
    }
}

/// The MCP methods answered without the model: everything but `tools/call`. `None` for a
/// method that needs the session (or is unknown, which the session answers).
pub fn rpc_local(method: &str) -> Option<Value> {
    match method {
        "initialize" => Some(json!({
            "protocolVersion": "2024-11-05",
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "sculta-mcp", "version": SCULTA_VERSION }
        })),
        "ping" => Some(json!({})),
        "tools/list" => Some(json!({ "tools": upstream::schema() })),
        _ => None,
    }
}

/// A name for an imported mesh: its file stem, made into a Sculta identifier.
fn part_name(path: &Path) -> String {
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("mesh");
    let mut name: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
        name.insert(0, 'm');
    }
    name
}

/// Run `f` with the process's working directory at `dir`, then put it back. The engine
/// resolves every relative path against the cwd and has no parameter for it. The cwd is
/// the process's, so every move holds one lock; nothing else here opens a relative path.
fn in_dir<T>(dir: Option<&Path>, f: impl FnOnce() -> T) -> T {
    static CWD: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let Some(dir) = dir else { return f() };
    let _held = CWD.lock().unwrap_or_else(|p| p.into_inner());
    let prev: Option<PathBuf> = std::env::current_dir().ok();
    let moved = std::env::set_current_dir(dir).is_ok();
    let out = f();
    if moved {
        if let Some(p) = prev {
            let _ = std::env::set_current_dir(p);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(s: &mut Session, code: &str) -> Outcome {
        s.tool("eval", &json!({ "code": code }), None)
    }

    #[test]
    fn eval_answers_what_sculta_mcp_answers() {
        let mut s = Session::new();
        let out = eval(&mut s, "plate = box(4, 2, 0.4)");
        assert!(!out.is_error, "{}", out.text);
        assert!(out.text.starts_with("OK ["), "{}", out.text);
        assert!(out.text.contains("plate: "), "{}", out.text);
        assert_eq!(s.part_names(), vec!["plate".to_string()]);
    }

    #[test]
    fn scalars_and_parts_persist_across_calls() {
        let mut s = Session::new();
        eval(&mut s, "w = 2\na = box(w, w, w)");
        let out = eval(&mut s, "b = cyl(w / 4, 3)");
        assert!(!out.is_error, "{}", out.text);
        assert_eq!(s.part_names().len(), 2);
    }

    #[test]
    fn strict_rolls_back_and_undo_reverts() {
        let mut s = Session::new();
        eval(&mut s, "a = box(1, 1, 1)");
        assert!(eval(&mut s, "b = nosuchop(1)").is_error);
        assert_eq!(s.part_names(), vec!["a".to_string()]);
        eval(&mut s, "b = box(1, 1, 1, at=(3, 0, 0))");
        let undo = s.tool("tx", &json!({ "action": "undo" }), None);
        assert!(!undo.is_error, "{}", undo.text);
        assert_eq!(s.part_names(), vec!["a".to_string()]);
    }

    #[test]
    fn the_window_frame_does_not_touch_the_agents_sync_line() {
        let mut s = Session::new();
        eval(&mut s, "a = box(1, 1, 1)");
        let before = s.summary()["sync"].clone();
        assert!(s.frame("iso", 128, None).is_some());
        assert_eq!(s.summary()["sync"], before);
    }

    #[test]
    fn a_frame_follows_undo() {
        let mut s = Session::new();
        eval(&mut s, "a = box(1, 1, 1)");
        let one = s.frame("iso", 96, None);
        eval(&mut s, "b = sphere(0.5, at=(2, 0, 0))");
        let two = s.frame("iso", 96, None);
        assert_ne!(one, two);
        s.tool("tx", &json!({ "action": "undo" }), None);
        assert_eq!(s.frame("iso", 96, None), one);
    }

    #[test]
    fn an_empty_model_has_no_frame() {
        assert!(Session::new().frame("quad", 64, None).is_none());
    }

    #[test]
    fn export_writes_into_the_callers_directory() {
        let dir = std::env::temp_dir().join(format!("sculta-clapp-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut s = Session::new();
        eval(&mut s, "a = box(1, 1, 1)");
        let out = s.tool("export", &json!({ "path": "a.stl" }), Some(&dir));
        assert!(!out.is_error, "{}", out.text);
        assert!(dir.join("a.stl").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn open_replaces_the_model_only_on_success() {
        let dir = std::env::temp_dir().join(format!("sculta-clapp-open-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let good = dir.join("good.sculta");
        let bad = dir.join("bad.sculta");
        std::fs::write(&good, "g = box(1, 2, 3)\n").unwrap();
        std::fs::write(&bad, "x = nosuchop(1)\n").unwrap();
        let mut s = Session::new();
        eval(&mut s, "a = box(1, 1, 1)");
        assert!(s.open(&bad, None).is_error);
        assert_eq!(s.part_names(), vec!["a".to_string()]);
        let out = s.open(&good, None);
        assert!(!out.is_error, "{}", out.text);
        assert_eq!(s.part_names(), vec!["g".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tools_list_is_upstreams_schema() {
        let tools = rpc_local("tools/list").unwrap()["tools"].clone();
        let names: Vec<&str> = tools.as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
        assert_eq!(names, vec!["eval", "inspect", "tx", "export"]);
    }

    #[test]
    fn a_mesh_becomes_a_part_named_like_its_file() {
        assert_eq!(part_name(Path::new("/x/My part.stl")), "My_part");
        assert_eq!(part_name(Path::new("/x/3d.obj")), "m3d");
    }
}
