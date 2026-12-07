//! The window process: Tauri over the same `AppState` the CLI drives.
//!
//! The plumbing — icon, window verbs, the `asset` bridge, the GUI↔CLI relay — is
//! [`clappkit::app`]. What is left here is this app: the state behind a mutex, the one
//! `apply` that reaches it, and the person's two file dialogs.

use crate::state::AppState;
use crate::CLI;
use clappkit::app::Reply;
use clappkit::{Control, WindowPolicy};
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::Mutex;

pub type Shared = Arc<Mutex<AppState>>;

/// The app's own mark, embedded so it can set its Dock/taskbar icon at runtime. The bytes
/// are per-app because they are its identity; the inset-and-apply dance is clappkit's.
const ICON_PNG: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/icon.png"));

/// What File ▸ Open reads and File ▸ Export writes (session.rs, upstream's exporters).
const OPENS: [&str; 6] = ["sculta", "step", "stp", "glb", "obj", "stl"];
const EXPORTS: [&str; 8] = ["glb", "step", "3mf", "stl", "obj", "svg", "png", "blend"];

pub fn run() {
    let state: Shared = Arc::new(Mutex::new(AppState::new()));
    let control = tauri::async_runtime::block_on(clappkit::connect_or_die(CLI));

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(state.clone())
        .manage(control.clone())
        .setup(move |app| {
            clappkit::app::apply_icon(app.handle(), ICON_PNG);
            let state = state.clone();
            let control = control.clone();
            clappkit::app::spawn_ipc(
                app.handle().clone(),
                CLI,
                WindowPolicy::default(),
                move |req, caller| {
                    let state = state.clone();
                    let control = control.clone();
                    async move { apply(&state, &control, &req, caller).await }
                },
            );
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![run_cmd, asset, open_file, export_file])
        .run(tauri::generate_context!())
        .expect("error while running sculta");
}

#[tauri::command]
async fn run_cmd(
    req: Value,
    state: State<'_, Shared>,
    control: State<'_, Control>,
    app: AppHandle,
) -> Result<Value, String> {
    let reply = apply(&state, &control, &req, None).await;
    clappkit::app::push_state(&app, reply.snapshot);
    Ok(reply.resp)
}

/// Declared here because `generate_handler!` cannot see a command from another crate.
#[tauri::command]
fn asset(path: String, control: State<'_, Control>) -> Option<String> {
    clappkit::app::avatar_uri(&path, &control)
}

/// File ▸ Open: the person picks a model, which becomes the live model.
#[tauri::command]
async fn open_file(
    state: State<'_, Shared>,
    control: State<'_, Control>,
    app: AppHandle,
) -> Result<Value, String> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Open a model")
        .add_filter("Models", &OPENS)
        .pick_file(move |f| {
            let _ = tx.send(f);
        });
    let Some(path) = rx.await.ok().flatten().and_then(|f| f.into_path().ok()) else {
        return Ok(json!({ "ok": true, "cancelled": true }));
    };
    let req = json!({ "cmd": "load", "path": path.to_string_lossy() });
    let reply = apply(&state, &control, &req, None).await;
    clappkit::app::push_state(&app, reply.snapshot);
    Ok(reply.resp)
}

/// File ▸ Export: the whole model, to a file the person names.
#[tauri::command]
async fn export_file(
    state: State<'_, Shared>,
    control: State<'_, Control>,
    app: AppHandle,
) -> Result<Value, String> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Export the model")
        .set_file_name("model.glb")
        .add_filter("Models and pictures", &EXPORTS)
        .save_file(move |f| {
            let _ = tx.send(f);
        });
    let Some(path) = rx.await.ok().flatten().and_then(|f| f.into_path().ok()) else {
        return Ok(json!({ "ok": true, "cancelled": true }));
    };
    let req = json!({ "cmd": "save", "path": path.to_string_lossy() });
    let reply = apply(&state, &control, &req, None).await;
    clappkit::app::push_state(&app, reply.snapshot);
    Ok(reply.resp)
}

/// One command, answered with BOTH the caller's response and the snapshot to broadcast —
/// taken under the same lock, so the window can never be shown a different moment than
/// the caller was told about.
async fn apply(state: &Shared, control: &Control, req: &Value, caller: Option<String>) -> Reply {
    let (resp, snapshot, emits) = {
        let mut s = state.lock().await;
        s.set_agents(control.roster());
        let (resp, emits) = s.handle(req, caller);
        (resp, s.snapshot(), emits)
    };
    control.emit_all(emits);
    Reply::new(resp, snapshot)
}
