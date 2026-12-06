//! The template forma — one binary, two roles: `forma app` is the window Clatch
//! launches, `forma <verb>` is the agent's CLI.
//!
//! Deliberately not `windows_subsystem = "windows"`. That applies to the whole image, but
//! this image is two roles: a GUI-subsystem process has no console, so every `println!`
//! in `cli.rs` would go nowhere and the agent's verbs would return empty. Clatch already
//! spawns the window with `CREATE_NO_WINDOW`.

mod app;
mod cli;
mod state;

const APP_ID: &str = "com.arfium.forma";
const CLI: &str = "forma";

fn main() {
    clappkit::role::main_dispatch(APP_ID, CLI, cli::run, app::run)
}
