//! Tauri's build step, plus the one thing this app takes from Forma's source rather than
//! from a library: forma-mcp's tool handler.
//!
//! forma-mcp is a binary crate — its four tools (`eval`, `inspect`, `tx`, `export`) live in
//! `main.rs` and no library exports them. The live model in the window has to answer
//! exactly what that server answers, so `session.rs` compiles the file itself, unchanged,
//! inside a module of its own. Two things stop a binary's `main.rs` from being `include!`d
//! as it is, and only those are taken out here, in OUT_DIR — never in `forma/`: its inner
//! `//!` doc lines (legal only at the top of a real file) and its `#[cfg(test)]` module,
//! whose tests belong to upstream's crate, not to this one.

use std::path::Path;

fn main() {
    tauri_build::build();

    let forma = Path::new(env!("CARGO_MANIFEST_DIR")).join("../forma");
    let mcp = forma.join("crates/forma-mcp/src/main.rs");
    println!("cargo:rerun-if-changed={}", mcp.display());
    let src = std::fs::read_to_string(&mcp).expect("forma/crates/forma-mcp/src/main.rs (the vendored Forma)");
    let body: String = src
        .lines()
        .skip_while(|l| l.starts_with("//!"))
        .collect::<Vec<_>>()
        .join("\n");
    // Upstream keeps its tests last; a handler file without them is the one we include.
    let body = match body.find("\n#[cfg(test)]\nmod tests") {
        Some(at) => &body[..at],
        None => &body[..],
    };
    // The seam session.rs relies on. If upstream renames it, fail here, by name.
    for needle in ["fn handle_tool_call(scene: &mut Scene, name: &str, args: &Value) -> ToolCallResult", "fn tools_schema() -> Value", "fn tool_call_content("] {
        assert!(body.contains(needle), "forma-mcp no longer has `{needle}` — session.rs must follow upstream");
    }
    let out = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("forma_mcp.rs");
    std::fs::write(out, body).expect("write forma_mcp.rs");

    // The engine's own version, for `initialize` and `status`: the workspace's, not ours.
    let cargo = forma.join("Cargo.toml");
    println!("cargo:rerun-if-changed={}", cargo.display());
    let manifest = std::fs::read_to_string(&cargo).expect("forma/Cargo.toml");
    let version = manifest
        .split("[workspace.package]")
        .nth(1)
        .and_then(|s| s.lines().find(|l| l.trim_start().starts_with("version")))
        .and_then(|l| l.split('"').nth(1))
        .expect("forma/Cargo.toml [workspace.package] version");
    println!("cargo:rustc-env=FORMA_VERSION={version}");
}
