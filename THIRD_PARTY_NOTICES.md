# Third-party notices

This app is GPL-3.0-or-later ([`LICENSE`](LICENSE)), because it links Sculta.

## Bundled

- **Sculta** 0.4.6 (wrong-nebula/sculta at `c2d1aa94b5be42c4445678d0114efd30eaaed51a`, in
  `sculta/`) — GPL-3.0-or-later. Linked into the app (sculta-core, sculta-lang, sculta-cad and
  sculta-mcp's tool handler), and shipped as its own four programs in `engine/`: `sculta`,
  `sculta-print`, `sculta-cad`, `sculta-server`. Source: this repository's `sculta/`, and
  upstream. Sculta's own Rust dependencies (serde, serde_json, thiserror, smallvec and their
  dependencies) are MIT or Apache-2.0, as `sculta/Cargo.lock` lists them.
- **Tauri** and **tauri-plugin-dialog** (Apache-2.0 / MIT) — the window and its file dialogs.
- **React** (MIT) — the window's UI.
- **clappkit** (Apache-2.0) — the shared foundation, in the `clappkit/` submodule.

The rest of the app's Rust dependencies are listed in `src-tauri/Cargo.lock`, each under
its own license (MIT, Apache-2.0 or both, and compatible terms).

## Not bundled

- **Blender** — `.blend` export runs it when it is installed (`BLENDER_BIN`, or `blender`
  on `PATH`); the app carries none of it.
- The icon and banner are the template's placeholders.
