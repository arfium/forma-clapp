# Third-party notices

This template bundles no third-party assets of its own. Its dependencies are declared in
`src-tauri/Cargo.toml` and `package.json` and carry their own licenses:

- **Tauri** (Apache-2.0 / MIT) — the window and its build tooling
- **React** (MIT) — the window's UI
- **clappkit** — the shared foundation, in this repo's `clappkit/` submodule

A fork that bundles a font, an icon set or a vendored runtime must add it here. That is
not a formality: `clappkit/docs/icons.md` requires a real or permissively licensed mark,
and this file is where the credit goes.
