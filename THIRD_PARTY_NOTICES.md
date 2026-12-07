# Third-party notices

This app is GPL-3.0-or-later ([`LICENSE`](LICENSE)), because it links Forma.

## Bundled

- **Forma** 0.4.5 (wrong-nebula/forma at `089f2dfd8d71e30730d143599926aa9b2fb90e79`, in
  `forma/`) — GPL-3.0-or-later. Linked into the app (forma-core, forma-lang, forma-cad and
  forma-mcp's tool handler), and shipped as its own four programs in `engine/`: `forma`,
  `forma-print`, `forma-cad`, `forma-server`. Source: this repository's `forma/`, and
  upstream. Forma's own Rust dependencies (serde, serde_json, thiserror, smallvec and their
  dependencies) are MIT or Apache-2.0, as `forma/Cargo.lock` lists them.
- **Tauri** and **tauri-plugin-dialog** (Apache-2.0 / MIT) — the window and its file dialogs.
- **React** (MIT) — the window's UI.
- **clappkit** (Apache-2.0) — the shared foundation, in the `clappkit/` submodule.

The rest of the app's Rust dependencies are listed in `src-tauri/Cargo.lock`, each under
its own license (MIT, Apache-2.0 or both, and compatible terms).

## Not bundled

- **Blender** — `.blend` export runs it when it is installed (`BLENDER_BIN`, or `blender`
  on `PATH`); the app carries none of it.
- The icon and banner are the template's placeholders.
