# Changelog

[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Pre-1.0, so a minor bump may
break: SemVer 0.x rules.

This file records **this template**. The contract it implements is versioned in
[`clappkit`](https://github.com/arfium/clappkit); the launcher is versioned in Clatch.

## [0.3.1] - 2026-09-08

### Changed
- A banner and a store listing written the way its publisher would write it, with
  `check-manifest` measuring the pictures rather than taking them on trust.
- A depot names one platform: packaging strips `launch` to the host's own OS key, which
  is what `clatch validate` now requires of a `.clapp`.
- clappkit through the K1-K5 series — local-file safety across store, paths and the
  avatar bridge, framing that trusts neither a length prefix nor a squatted name,
  env-driven execution and the one-time token no longer leaking, and `install_root`'s
  ascent bounded so a distant `clatch.json` cannot pass for the root.

### Fixed
- The `unused_mut` warning every Windows build printed, from clappkit's
  `private_fallback_dir`.
- clappkit's two binding tests spelled a unix socket path on Windows, where the transport
  is a named pipe. Its `cargo test --workspace` there was 70 passed / 2 failed; it is
  82 / 0 now.

## [0.3.0] - 2026-08-23

### Removed
- `scripts/macos-shortcut.sh` and `scripts/macos-dev-app.sh`. The first duplicated
  `clatch shortcut <id>`, which the launcher already provides; the second wrapped one
  environment variable (`CLATCH_STANDALONE=1 bin/clapp app`) and still carried another
  app's bundle id, copied and never updated.
- `PUBLISHING.md`. It described the Arfium publisher API — endpoints, request bodies,
  review states — which clatch-server owns and can change without asking us. A copy on
  this side could only ever become a stale one that publishers trusted. The account of
  publishing is clatch-server's `docs/publishing.md`.

### Added
- `npm run check` for `scripts/check-manifest.mjs`, which until now only CI invoked.

## [0.2.0] - 2026-08-05

### Changed
- **Ported to Rust + Tauri v2 on the `clappkit` submodule**, the stack every real clapp
  uses. The template had stayed Swift/SwiftUI, so the thing people were told to fork was
  not the thing anyone had built — which is also where the documentation rot came from.
  The Swift tree is gone rather than kept as a reference; it had stopped being one.
- The demo is unchanged in behaviour: a shared `message` and `count`, a `note` from the
  agent, `changed` (context) on a human edit and `poke` (run) on the button. The rule that
  only user actions signal is enforced in `state.rs` and held by a test, rather than left
  as prose.
- `scripts/rename.sh` reads identity from `clatch.json` instead of a source file, so a
  fork edits one file and everything follows.

## [0.1.0] - 2026-07-15

### Added
- The first template: one binary, two roles — a window for the human and a CLI for the
  agent over one shared state.
- Both channels wired: the app's own GUI↔CLI socket, and the Clatch control pipe with the
  run-only-under-Clatch bootstrap and a standalone dev hatch.
- Both signal modes demonstrated: `run` (wakes the agent now) and `context` (told at its
  next turn).
- `npm run verify`: build, package, validate, and prove the two surfaces talk over the
  socket through the packaged binary.
