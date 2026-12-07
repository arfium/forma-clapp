//! Sculta as a clapp:cli — the launcher in front of Sculta's own programs.
//!
//! `sculta <verb>` picks one of upstream's five programs and becomes it: nothing is parsed,
//! added or removed, so every flag, message and exit code an agent gets is upstream's. The
//! launcher's only words of its own are `sculta help` and the sentence for a verb that does
//! not exist.
//!
//! ```text
//! <depot>/clatch.json
//! <depot>/bin/sculta              this launcher (bin/sculta.exe on Windows)
//! <depot>/engine/sculta           upstream sculta-cli: eval, lint, render, draw, inspect, spec, version
//! <depot>/engine/sculta-print     upstream sculta-print
//! <depot>/engine/sculta-cad       upstream sculta-cad
//! <depot>/engine/sculta-server    upstream sculta-server
//! <depot>/engine/sculta-mcp       upstream sculta-mcp
//! ```
//!
//! All five are built from `sculta/` with upstream's lockfile and its `static-release`
//! profile (scripts/build-engine.sh).

use std::path::{Path, PathBuf};
use std::process::Command;

const CLI: &str = "sculta";

const HELP: &str = r#"sculta - Sculta, a pure-Rust 3D modelling engine (solids, booleans, CAD and print export).

You model in Sculta-Pipe, a small declarative language. `sculta spec` prints it — read it first;
`sculta spec --topic deform|curves|uv|remesh|scene` adds one topic. A model is a script file:
write it, build it with `sculta eval`, look at the render, change the file, build it again. For
a model that lives between calls, `sculta mcp` is a session.

Building and checking a script (upstream's `sculta`):
  sculta eval [file|-] [--scene] [--out FILE] [--render PNG] [--view VIEW] [--size PX] [--draw SVG] [--critique] [--profile P] [--json] …
                                build a script and write what it asks for: a mesh or CAD file
                                (.glb .step .3mf .stl .obj .blend), a studio render, a blueprint
  sculta lint [file|-] [--profile general|mechanical|print] [--contact-tolerance LEN] [--report-disjoint] [--json] …
                                geometric lint and assembly contact graph of a script
  sculta render --out PNG [--scene] [--view quad|front|back|right|left|top|iso] [--size PX] [file|-]
                                studio preview of a script, no GPU
  sculta draw --out SVG [--scene] [file|-]
                                three-view dimensioned blueprint of a script
  sculta inspect <mesh.glb|.obj|.stl> [--unit U] [--yup|--no-yup] [--json]
                                invariants of a mesh file: watertight, manifold, genus, volume
  sculta spec [--topic TOPIC] [--gbnf] [--dialect pipe|compact]
                                the Sculta-Pipe spec; --gbnf is its grammar for constrained decoding
  sculta version                the engine's version

A session (upstream's `sculta-mcp`):
  sculta mcp                    a stdio MCP server with four tools — eval, inspect, tx (checkpoint,
                                rollback, undo, reset) and export — on one model that lives as long
                                as the process. For an MCP client; it reads JSON-RPC on stdin.

Sculta's other programs:
  sculta print check|orient|export|profiles|version|--mcp …
                                3D printing (sculta-print): DFM audit and heatmap, orientation,
                                slicer-ready .3mf/.step, printer and material profiles
  sculta cad inspect-step|import-step|cnc-check|fit|hardware|params|probe|--mcp …
                                mechanical CAD (sculta-cad): STEP import, CNC machinability, ISO 286
                                fits, metric hardware, parametric sliders, surface probing
  sculta server [--bind 127.0.0.1:8080] [--workers N]
                                Sculta's HTTP service (sculta-server), in the foreground until stopped
  sculta help                   this help, then each program's own usage

Exit codes, as upstream's: 0 ok, 1 script, I/O or export error, 2 bad usage, 3 the strict
manifold check failed. Paths are read from and written to your working directory. .blend export
needs Blender (BLENDER_BIN, or blender on PATH)."#;

/// What a command line asks for.
#[derive(Debug, PartialEq)]
enum Route {
    Help,
    /// Become this program with these arguments.
    Run(&'static str, Vec<String>),
    /// Not a verb: the sentence to print, exit 2.
    Usage(String),
}

/// Sculta 0.1 had a window and a live model; its verbs went with it. Each still answers,
/// with the way to do the same thing now.
const GONE: [(&str, &str); 7] = [
    ("open", "there is no window; build a script with `sculta eval`, or inspect a mesh with `sculta inspect <file>`"),
    ("apply", "there is no live model; write the script to a file and run `sculta eval <file>`, or keep a model between calls with `sculta mcp`"),
    ("tx", "checkpoints belong to a session: `sculta mcp` has `tx`; for a script file, a copy of the file is the checkpoint"),
    ("export", "export is part of the build: `sculta eval <file> --out model.step` (or .glb .3mf .stl .obj .blend)"),
    ("status", "there is no live model to report; `sculta version` is the engine's version"),
    ("focus", "there is no window"),
    ("close", "there is no window"),
];

fn route(args: &[String]) -> Route {
    let Some(verb) = args.first() else { return Route::Help };
    let rest = || args[1..].to_vec();
    match verb.as_str() {
        "help" | "-h" | "--help" => Route::Help,
        "eval" | "lint" | "render" | "draw" | "inspect" | "spec" | "version" | "--version" | "-V" => {
            Route::Run("sculta", args.to_vec())
        }
        "print" => Route::Run("sculta-print", rest()),
        "cad" => Route::Run("sculta-cad", rest()),
        "server" => Route::Run("sculta-server", rest()),
        "mcp" => Route::Run("sculta-mcp", rest()),
        other => match GONE.iter().find(|(v, _)| *v == other) {
            Some((v, how)) => Route::Usage(format!("{CLI} {v}: {how}")),
            None => Route::Usage(format!("unknown command: {other} (try: {CLI} help)")),
        },
    }
}

/// The depot's root: the nearest directory above this executable that holds `clatch.json`
/// (a bounded climb, as clappkit's own install_root does). `SCULTA_CLAPP_DEPOT` points a
/// development build at an assembled `pkg/`.
fn depot() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("SCULTA_CLAPP_DEPOT").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    let exe = std::env::current_exe().ok()?;
    let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
    exe.ancestors().skip(1).take(4).find(|d| d.join("clatch.json").is_file()).map(Path::to_path_buf)
}

/// One of Sculta's programs: in the depot's `engine/`, or — running straight out of a Cargo
/// target — in `target/static-release/`, where build-engine.sh leaves it.
fn program(name: &str) -> Result<PathBuf, String> {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let installed = depot().map(|root| root.join("engine").join(&file));
    if let Some(p) = installed.as_ref().filter(|p| p.is_file()) {
        return Ok(p.clone());
    }
    // A checkout's root holds clatch.json too, with no engine/ under it: a Cargo build
    // running from target/release looks beside its profile directory instead.
    let dev = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.parent()?.join("static-release").join(&file)));
    match (dev, installed) {
        (Some(p), _) if p.is_file() => Ok(p),
        (_, Some(p)) => Err(format!("{name} is missing from this install ({}); reinstall the app", p.display())),
        _ => Err(format!("{name} is not built; run scripts/build-engine.sh")),
    }
}

/// Become `cmd`: on unix the process image is replaced, so the terminal, stdin, the signals
/// and the exit code are the program's own. Windows has no exec; the child inherits the
/// console and its exit code is passed on. Returns only on failure.
fn become_(mut cmd: Command) -> std::io::Error {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.exec()
    }
    #[cfg(not(unix))]
    {
        match cmd.status() {
            Ok(status) => std::process::exit(status.code().unwrap_or(1)),
            Err(e) => e,
        }
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("{CLI}: {msg}");
    std::process::exit(1)
}

/// This launcher's manual, then each program's own `--help`, printed by the program itself
/// so it cannot go stale. sculta-mcp has no help: it is a server and would wait on stdin.
fn help() -> ! {
    println!("{HELP}");
    for name in ["sculta", "sculta-print", "sculta-cad", "sculta-server"] {
        if let Ok(path) = program(name) {
            println!("\n-------- {name} --help --------\n");
            let _ = Command::new(path).arg("--help").status();
        }
    }
    std::process::exit(0)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match route(&args) {
        Route::Help => help(),
        Route::Usage(msg) => {
            // Bad usage exits 2, as upstream's programs do.
            eprintln!("{msg}");
            std::process::exit(2)
        }
        Route::Run(name, args) => {
            let path = program(name).unwrap_or_else(|e| fail(&e));
            let mut cmd = Command::new(path);
            cmd.args(args);
            let err = become_(cmd);
            fail(&format!("could not run {name}: {err}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(line: &str) -> Route {
        route(&line.split_whitespace().map(String::from).collect::<Vec<_>>())
    }
    fn run(name: &'static str, line: &str) -> Route {
        Route::Run(name, line.split_whitespace().map(String::from).collect())
    }

    #[test]
    fn upstreams_own_verbs_go_to_sculta_whole() {
        assert_eq!(r("eval part.sculta --out part.step"), run("sculta", "eval part.sculta --out part.step"));
        assert_eq!(r("inspect part.glb --json"), run("sculta", "inspect part.glb --json"));
        assert_eq!(r("spec --gbnf"), run("sculta", "spec --gbnf"));
        assert_eq!(r("--version"), run("sculta", "--version"));
    }

    #[test]
    fn the_other_programs_get_what_follows_their_word() {
        assert_eq!(r("print check part.glb --json"), run("sculta-print", "check part.glb --json"));
        assert_eq!(r("cad fit 10 H7 g6"), run("sculta-cad", "fit 10 H7 g6"));
        assert_eq!(r("server --bind 127.0.0.1:9000"), run("sculta-server", "--bind 127.0.0.1:9000"));
        assert_eq!(r("mcp"), run("sculta-mcp", ""));
    }

    #[test]
    fn nothing_and_help_are_the_manual() {
        assert_eq!(r(""), Route::Help);
        assert_eq!(r("-h"), Route::Help);
        assert_eq!(r("help"), Route::Help);
    }

    #[test]
    fn the_windows_verbs_say_what_to_do_instead() {
        let Route::Usage(msg) = r("apply 'a = box(1,1,1)'") else { panic!() };
        assert!(msg.contains("sculta eval"), "{msg}");
        let Route::Usage(msg) = r("export out.step") else { panic!() };
        assert!(msg.contains("--out"), "{msg}");
        let Route::Usage(msg) = r("frobnicate") else { panic!() };
        assert!(msg.starts_with("unknown command: frobnicate"), "{msg}");
    }
}
