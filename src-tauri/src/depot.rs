//! Where Forma's own programs are. The one-shot verbs run them untouched, so every flag,
//! message and exit code an agent gets is upstream's.
//!
//! ```text
//! <depot>/clatch.json
//! <depot>/bin/Forma.app/Contents/MacOS/forma     this binary (bin/forma.exe on Windows)
//! <depot>/engine/forma                           upstream forma-cli
//! <depot>/engine/forma-print                     upstream forma-print
//! <depot>/engine/forma-cad                       upstream forma-cad
//! <depot>/engine/forma-server                    upstream forma-server
//! ```
//!
//! All four are built from `forma/` with upstream's own lockfile and `static-release`
//! profile (scripts/build-engine.sh). An executable carries the host's suffix on Windows.

use std::path::PathBuf;

/// The engine programs, by the name upstream gives each binary.
pub const ENGINE: [&str; 4] = ["forma", "forma-print", "forma-cad", "forma-server"];

/// The depot's root. `FORMA_CLAPP_DEPOT` points a development build at an assembled
/// `pkg/`; an installed copy finds its own.
pub fn root() -> PathBuf {
    if let Some(dir) = std::env::var_os("FORMA_CLAPP_DEPOT").filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    clappkit::paths::install_root()
}

/// One engine program: in the depot's `engine/`, or — running straight out of a Cargo
/// target — beside this binary's profile directory, where build-engine.sh leaves it.
pub fn engine(name: &str) -> Result<PathBuf, String> {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let installed = root().join("engine").join(&file);
    if installed.is_file() {
        return Ok(installed);
    }
    let dev = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent()?.parent().map(|t| t.join("static-release").join(&file)));
    match dev {
        Some(p) if p.is_file() => Ok(p),
        _ => Err(format!("{name} is missing from this install ({}); reinstall the app", installed.display())),
    }
}
