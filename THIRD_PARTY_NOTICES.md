# Third-party notices

This package is GPL-3.0-or-later ([`LICENSE`](LICENSE)), as Sculta is.

## Bundled

- **Sculta** 0.4.6 (wrong-nebula/sculta at `c2d1aa94b5be42c4445678d0114efd30eaaed51a`, in
  `sculta/`) — GPL-3.0-or-later. Shipped as its own five programs in `engine/`, built from
  that tree unchanged: `sculta`, `sculta-print`, `sculta-cad`, `sculta-server`, `sculta-mcp`.
  Source: this repository's `sculta/`, and upstream. Sculta's own Rust dependencies (serde,
  serde_json, thiserror, smallvec and their dependencies) are MIT or Apache-2.0, as
  `sculta/Cargo.lock` lists them.

The launcher in `bin/` (`src/main.rs`) uses the Rust standard library only.

## Not bundled

- **Blender** — `.blend` export runs it when it is installed (`BLENDER_BIN`, or `blender`
  on `PATH`); the package carries none of it.
