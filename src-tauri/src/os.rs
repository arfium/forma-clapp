//! The only file that names an OS: handing the process over to an engine program, and
//! starting the window detached from the shell that asked for it.

use std::process::Command;

/// Become `cmd`: on unix the process image is replaced, so the terminal, the signals and
/// the exit code are the engine's own. Windows has no exec; the child inherits the
/// console and its exit code is passed on. Returns only on failure.
pub fn become_(mut cmd: Command) -> std::io::Error {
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

/// The window outlives the CLI call that started it: its own process group on unix, no
/// console and a new group on Windows.
pub fn detach(cmd: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
}
