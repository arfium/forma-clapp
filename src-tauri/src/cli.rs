//! The agent's CLI. `sculta help` is its whole manual: this app's part, then the engine
//! programs' own usage, printed by the programs themselves so it cannot go stale.
//!
//! Two families. The live verbs drive the model the window shows, through sculta-mcp's own
//! four tools (session.rs). The one-shot verbs are Sculta's own command lines — sculta,
//! sculta-print, sculta-cad, sculta-server — run untouched, with or without the window.

use crate::{depot, os, session, APP_ID, CLI};
use serde_json::{json, Value};
use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const HELP: &str = r#"sculta - Sculta, a pure-Rust 3D modelling engine (solids, booleans, CAD and print export), as a
desktop app.

You model in Sculta-Pipe, a small declarative language. `sculta spec` prints it — read it first;
`sculta spec --topic deform|curves|uv|normals|remesh|scene` adds one topic. The person watches the
LIVE MODEL in the Sculta window, and every change you make with the live verbs appears there.

The live model (shared with the window; parts, scalar variables and checkpoints persist between calls):
  sculta open [file]            open the window (started if needed); with a .sculta script or a
                                .step/.stp/.glb/.obj/.stl file, make that the live model
  sculta apply <code|file|->    run Sculta-Pipe on the live model (sculta-mcp's `eval`). Strict by
                                default: a non-manifold result is rolled back. Lints itself.
           [--no-strict] [-o|--out PATH]... [--scene] [--part NAME] [--view VIEW] [--size PX] [--json]
                                --out exports or renders after the build (.png .glb .step .3mf
                                .stl .obj .svg .blend); --scene takes every part, not just the last
  sculta inspect [--part NAME | --lint | --topic TOPIC] [--json]
                                the live model's invariants; one part's CAD facts (planes, bores,
                                symmetry, wall thickness); the full lint and contact graph; a topic
  sculta inspect <mesh.glb|.obj|.stl> [--unit U] [--yup|--no-yup] [--json]
                                given a file: Sculta's own mesh inspector, without the window
  sculta tx checkpoint|rollback|undo|reset [tag] [--json]
                                snapshots of the live model (apply already rolls back failures)
  sculta export <path>... [--scene] [--part NAME] [--view VIEW] [--size PX] [--json]
                                write the live model: .glb .step .3mf .stl .obj .svg .blend .png
  sculta status [--json]        the live model (parts, unit, revision, sync) and the view and part
                                the person is looking at; does not start the app (exit 1 if down)
  sculta mcp                    a stdio MCP server — sculta-mcp's eval, inspect, tx and export — on
                                the live model, for an MCP client
  sculta focus                  bring the window to the front
  sculta close                  quit the app

Sculta's own command line, one-shot and without the window — upstream's flags and exit codes:
  sculta eval [file|-] [--scene] [--out FILE] [--render PNG] [--draw SVG] [--critique] [--profile P] [--json] …
                                build a script from scratch and write what it asks for
  sculta lint [file|-] [--profile general|mechanical|print] [--contact-tolerance LEN] [--report-disjoint] [--json] …
                                geometric lint and assembly contact graph of a script
  sculta render --out PNG [--scene] [--view VIEW] [--size PX] [file|-]
                                studio preview of a script, no GPU
  sculta draw --out SVG [--scene] [file|-]
                                three-view dimensioned blueprint of a script
  sculta spec [--topic TOPIC] [--gbnf] [--dialect pipe|compact]
                                the Sculta-Pipe spec; --gbnf is its grammar for constrained decoding
  sculta version                the engine's version
  sculta print check|orient|export|profiles|version|--mcp …
                                3D printing (sculta-print): DFM audit and heatmap, orientation,
                                slicer-ready .3mf/.step, printer and material profiles
  sculta cad inspect-step|import-step|cnc-check|fit|hardware|params|probe|--mcp …
                                mechanical CAD (sculta-cad): STEP import, CNC machinability, ISO 286
                                fits, metric hardware, parametric sliders, surface probing
  sculta server [--bind 127.0.0.1:8080] [--workers N]
                                Sculta's HTTP service (sculta-server), in the foreground until stopped
  sculta help                   this help, then each engine program's own usage

Exit codes, as upstream's: 0 ok, 1 script, I/O or export error, 2 bad usage, 3 the strict
manifold check failed. Paths in a live call (--out, export, import("…") in code) are read from
your working directory. .blend export needs Blender (BLENDER_BIN, or blender on PATH).

The live verbs reach the app over a local socket, which a sandbox blocks. If one fails that way,
run it again with escalated permissions.

You do not poll. When the person changes the model in the window (opens a file, undoes a step),
you are told as context: `model.changed`."#;

pub async fn run(args: Vec<String>) -> ! {
    let verb = args.first().map(String::as_str).unwrap_or("help");
    let rest = &args[1..];
    match verb {
        "help" | "-h" | "--help" => help(),
        "open" => open(rest).await,
        "apply" => apply(rest).await,
        "inspect" => inspect(&args).await,
        "tx" => tx(rest).await,
        "export" => export(rest).await,
        "status" => status(rest).await,
        "mcp" => mcp().await,
        "focus" => {
            ensure_app().await;
            ask(&json!({ "cmd": "focus" })).await;
            std::process::exit(0)
        }
        "close" => {
            // Not running is already closed.
            let _ = clappkit::ipc::request(CLI, &json!({ "cmd": "quit" })).await;
            std::process::exit(0)
        }
        "eval" | "lint" | "render" | "draw" | "spec" | "version" => engine("sculta", &args),
        "print" => engine("sculta-print", rest),
        "cad" => engine("sculta-cad", rest),
        "server" => engine("sculta-server", rest),
        other => usage(&format!("unknown command: {other} (try: {CLI} help)")),
    }
}

/// This app's manual, then each engine program's own `--help`.
fn help() -> ! {
    println!("{HELP}");
    for name in depot::ENGINE {
        if let Ok(path) = depot::engine(name) {
            println!("\n-------- {name} --help --------\n");
            let _ = Command::new(path).arg("--help").status();
        }
    }
    std::process::exit(0)
}

/// Replace this process with one of Sculta's programs. Nothing is parsed, added or removed.
fn engine(name: &str, args: &[String]) -> ! {
    let path = depot::engine(name).unwrap_or_else(|e| fail(&e));
    let mut cmd = Command::new(path);
    cmd.args(args);
    let err = os::become_(cmd);
    fail(&format!("could not run {name}: {err}"))
}

// ── the live model ──────────────────────────────────────────────────────────────────

/// The flags the live verbs share, parsed out of `rest`; positionals are returned.
#[derive(Default)]
struct Flags {
    json: bool,
    strict: Option<bool>,
    out: Vec<String>,
    scene: bool,
    part: Option<String>,
    view: Option<String>,
    size: Option<u64>,
    lint: bool,
    topic: Option<String>,
}

fn parse(rest: &[String], verb: &str, allowed: &[&str]) -> (Flags, Vec<String>) {
    let mut f = Flags::default();
    let mut pos = Vec::new();
    let mut i = 0;
    while i < rest.len() {
        let a = rest[i].as_str();
        let flag = match a {
            "-o" => "--out",
            other => other,
        };
        if flag.starts_with("--") && !allowed.contains(&flag) {
            usage(&format!("{CLI} {verb}: unknown flag {a} (try: {CLI} help)"));
        }
        let takes_value = ["--out", "--part", "--view", "--topic", "--size"].contains(&flag);
        let value = if takes_value {
            i += 1;
            rest.get(i).cloned().unwrap_or_else(|| usage(&format!("{CLI} {verb}: {a} needs a value")))
        } else {
            String::new()
        };
        match flag {
            "--json" => f.json = true,
            "--strict" => f.strict = Some(true),
            "--no-strict" => f.strict = Some(false),
            "--scene" => f.scene = true,
            "--lint" => f.lint = true,
            "--out" => f.out.push(value),
            "--part" => f.part = Some(value),
            "--view" => f.view = Some(value),
            "--topic" => f.topic = Some(value),
            "--size" => {
                f.size = Some(value.parse().unwrap_or_else(|_| usage(&format!("{CLI} {verb}: --size takes pixels, got {value}"))));
            }
            _ => pos.push(rest[i].clone()),
        }
        i += 1;
    }
    (f, pos)
}

/// `part`, `scene`, `view` and `size`, as sculta-mcp's `eval` and `export` take them.
fn output_args(args: &mut Value, f: &Flags) {
    if f.scene {
        args["scene"] = json!(true);
    }
    if let Some(p) = &f.part {
        args["part"] = json!(p);
    }
    if let Some(v) = &f.view {
        args["view"] = json!(v);
    }
    if let Some(s) = f.size {
        args["size"] = json!(s);
    }
}

async fn apply(rest: &[String]) -> ! {
    let allowed = ["--json", "--strict", "--no-strict", "--out", "--scene", "--part", "--view", "--size"];
    let (f, pos) = parse(rest, "apply", &allowed);
    if pos.len() > 1 {
        usage(&format!("{CLI} apply takes one script: code in quotes, a file, or - for stdin"));
    }
    let code = match pos.first().map(String::as_str) {
        Some("-") => stdin(),
        Some(p) if Path::new(p).is_file() => {
            std::fs::read_to_string(p).unwrap_or_else(|e| fail(&format!("cannot read {p}: {e}")))
        }
        Some(code) => code.to_string(),
        None if !std::io::stdin().is_terminal() => stdin(),
        None => usage(&format!("usage: {CLI} apply <code|file|->   (see {CLI} spec)")),
    };
    let mut args = json!({ "code": code });
    if let Some(s) = f.strict {
        args["strict"] = json!(s);
    }
    if !f.out.is_empty() {
        args["out"] = json!(f.out);
    }
    output_args(&mut args, &f);
    live("eval", args, f.json).await
}

async fn inspect(args: &[String]) -> ! {
    // A file means upstream's mesh inspector. Its value-taking flags are skipped so their
    // values are not mistaken for the file.
    let rest = &args[1..];
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--unit" | "-u" | "--part" | "--topic" => i += 2,
            a if a.starts_with('-') => i += 1,
            _ => engine("sculta", args),
        }
    }
    let (f, _) = parse(rest, "inspect", &["--json", "--part", "--lint", "--topic"]);
    let mut a = json!({});
    if let Some(p) = &f.part {
        a["part"] = json!(p);
    }
    if f.lint {
        a["lint"] = json!(true);
    }
    if let Some(t) = &f.topic {
        a["topic"] = json!(t);
    }
    live("inspect", a, f.json).await
}

async fn tx(rest: &[String]) -> ! {
    let (f, pos) = parse(rest, "tx", &["--json"]);
    let Some(action) = pos.first() else {
        usage(&format!("usage: {CLI} tx checkpoint|rollback|undo|reset [tag]"))
    };
    let mut a = json!({ "action": action });
    if let Some(tag) = pos.get(1) {
        a["tag"] = json!(tag);
    }
    live("tx", a, f.json).await
}

async fn export(rest: &[String]) -> ! {
    let (f, paths) = parse(rest, "export", &["--json", "--scene", "--part", "--view", "--size"]);
    if paths.is_empty() {
        usage(&format!("usage: {CLI} export <path>... [--scene] [--part NAME] [--view VIEW] [--size PX]"));
    }
    let mut a = json!({ "paths": paths });
    output_args(&mut a, &f);
    live("export", a, f.json).await
}

/// One of sculta-mcp's tools on the live model, printed the way upstream's CLI prints: the
/// text on stdout, an error's on stderr, and its exit code.
async fn live(tool: &str, args: Value, as_json: bool) -> ! {
    ensure_app().await;
    let v = ask(&json!({ "cmd": "tool", "name": tool, "args": args, "cwd": cwd() })).await;
    let is_err = v.get("isError").and_then(Value::as_bool).unwrap_or(false);
    let text = v.get("text").and_then(Value::as_str).unwrap_or("");
    if as_json {
        println!("{}", json!({ "ok": !is_err, "text": text, "revision": v.get("revision") }));
    } else if is_err {
        eprintln!("{text}");
    } else {
        println!("{text}");
    }
    let code = if !is_err {
        0
    } else if sculta_lang::is_invariant_violation_err(text) {
        3
    } else {
        1
    };
    std::process::exit(code)
}

async fn open(rest: &[String]) -> ! {
    let (f, pos) = parse(rest, "open", &["--json"]);
    ensure_app().await;
    ask(&json!({ "cmd": "focus" })).await;
    match pos.first() {
        Some(file) => {
            let v = ask(&json!({ "cmd": "load", "path": file, "cwd": cwd() })).await;
            let is_err = v.get("isError").and_then(Value::as_bool).unwrap_or(false);
            let text = v.get("text").and_then(Value::as_str).unwrap_or("");
            if f.json {
                println!("{}", json!({ "ok": !is_err, "text": text, "revision": v.get("revision") }));
            } else if is_err {
                eprintln!("{text}");
            } else {
                println!("{text}");
            }
            std::process::exit(if is_err { 1 } else { 0 })
        }
        None => {
            let v = ask(&json!({ "cmd": "status" })).await;
            print_status(&v, f.json);
            std::process::exit(0)
        }
    }
}

async fn status(rest: &[String]) -> ! {
    let (f, _) = parse(rest, "status", &["--json"]);
    match clappkit::ipc::request(CLI, &with_agent(json!({ "cmd": "status" }))).await {
        Ok(v) => print_status(&v, f.json),
        // Exit 1, as every live verb does without its app: a probe must be able to tell.
        Err(e) if e.to_string().contains("not running") => {
            if f.json {
                println!("{}", json!({ "running": false }));
            }
            fail(&format!("not running: there is no live model. `{CLI} open` starts the window."))
        }
        Err(e) => fail(&e.to_string()),
    }
    std::process::exit(0)
}

fn print_status(v: &Value, as_json: bool) {
    if as_json {
        let mut v = v.clone();
        if let Some(o) = v.as_object_mut() {
            o.remove("ok");
            o.insert("running".into(), json!(true));
        }
        println!("{v}");
        return;
    }
    let m = &v["model"];
    let parts = m["parts"].as_array().cloned().unwrap_or_default();
    println!(
        "sculta {} · live model r{} · {} part{} · unit {}",
        v["sculta"].as_str().unwrap_or("?"),
        m["revision"],
        parts.len(),
        if parts.len() == 1 { "" } else { "s" },
        m["unit"].as_str().unwrap_or("m"),
    );
    for p in &parts {
        let size: Vec<String> = p["size"].as_array().map(|a| a.iter().map(|x| format!("{:.3}", x.as_f64().unwrap_or(0.0))).collect()).unwrap_or_default();
        println!(
            "  {}  V={} F={} WT={} NM={} g={} vol={:.4} size=[{}]",
            p["name"].as_str().unwrap_or("?"),
            p["verts"],
            p["faces"],
            if p["watertight"] == json!(true) { "ok" } else { "BAD" },
            p["nonManifold"],
            p["genus"],
            p["volume"].as_f64().unwrap_or(0.0),
            size.join(", "),
        );
    }
    if let Some(sync) = m["sync"].as_str() {
        println!("{sync}");
    }
    let looking = match v["part"].as_str() {
        Some(p) => format!("part {p}"),
        None => "the whole model".into(),
    };
    println!("window: {} view, showing {looking}", v["view"].as_str().unwrap_or("iso"));
    if let Some(file) = v["file"].as_str() {
        println!("opened from: {file}");
    }
}

/// `sculta mcp`: sculta-mcp's stdio JSON-RPC, one request per line, on the live model.
/// `initialize`, `ping` and `tools/list` are answered here; each `tools/call` goes to the
/// window's session, which is started on the first one.
async fn mcp() -> ! {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let mut stdout = tokio::io::stdout();
    let here = cwd();
    let mut started = false;
    while let Ok(Some(line)) = lines.next_line().await {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let resp = match serde_json::from_str::<Value>(line) {
            Err(e) => json!({ "jsonrpc": "2.0", "id": null,
                "error": { "code": -32700, "message": format!("parse error: {e}") } }),
            Ok(req) => {
                // A notification has no id and gets no answer.
                let Some(id) = req.get("id").cloned() else { continue };
                let method = req.get("method").and_then(Value::as_str).unwrap_or("");
                match session::rpc_local(method) {
                    Some(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
                    None => {
                        if !started {
                            ensure_app().await;
                            started = true;
                        }
                        let ask = with_agent(json!({ "cmd": "mcp", "request": req, "cwd": here }));
                        match clappkit::ipc::request(CLI, &ask).await {
                            Ok(v) => v,
                            Err(e) => json!({ "jsonrpc": "2.0", "id": id,
                                "error": { "code": -32603, "message": e.to_string() } }),
                        }
                    }
                }
            }
        };
        let mut bytes = serde_json::to_vec(&resp).unwrap_or_default();
        bytes.push(b'\n');
        if stdout.write_all(&bytes).await.is_err() || stdout.flush().await.is_err() {
            break;
        }
    }
    std::process::exit(0)
}

// ── the app ─────────────────────────────────────────────────────────────────────────

/// Start the window if it is not running. `sculta app` with no Clatch identity asks Clatch
/// to run the installed app (protocol.md § 1, the relaunch path), so this works from any
/// shell; with CLATCH_STANDALONE set it simply starts.
async fn ensure_app() {
    if clappkit::ipc::request(CLI, &json!({ "cmd": "ping" })).await.is_ok() {
        return;
    }
    let exe = std::env::current_exe().unwrap_or_else(|e| fail(&format!("cannot find myself: {e}")));
    let mut cmd = Command::new(exe);
    cmd.arg("app")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    os::detach(&mut cmd);
    if let Err(e) = cmd.spawn() {
        fail(&format!("could not start the app: {e}"));
    }
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if clappkit::ipc::request(CLI, &json!({ "cmd": "ping" })).await.is_ok() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    fail(&format!("the app did not start within 30 s. Start it with `clatch run {APP_ID}`."));
}

/// Who is calling. Clatch injects CLATCH_AGENT_ID into every agent's shell; outside Clatch
/// the call is still the agent's, never the person's, so it can never raise a signal.
fn with_agent(mut req: Value) -> Value {
    let agent = std::env::var("CLATCH_AGENT_ID").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| CLI.into());
    if let Some(obj) = req.as_object_mut() {
        obj.insert("agent".into(), Value::String(agent));
    }
    req
}

/// One request to the running app. A refusal or an unreachable app ends the process with
/// the reason, exit 1.
async fn ask(req: &Value) -> Value {
    match clappkit::ipc::request(CLI, &with_agent(req.clone())).await {
        Ok(v) if v.get("ok").and_then(Value::as_bool) == Some(false) => {
            fail(v.get("error").and_then(Value::as_str).unwrap_or("refused"))
        }
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}

fn cwd() -> String {
    std::env::current_dir().map(|d: PathBuf| d.to_string_lossy().into_owned()).unwrap_or_default()
}

fn stdin() -> String {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap_or_else(|e| fail(&format!("cannot read stdin: {e}")));
    s
}

fn fail(msg: &str) -> ! {
    eprintln!("{CLI}: {msg}");
    std::process::exit(1)
}

/// Bad usage exits 2, as upstream's CLI does.
fn usage(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(2)
}
