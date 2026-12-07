# Sculta

[Sculta](https://github.com/wrong-nebula/sculta), a pure-Rust headless 3D modelling engine
built for AI agents, as a Clatch command line. Sculta builds watertight solids from
Sculta-Pipe, a small declarative language: primitives, booleans, bevels, shells, sweeps,
gears, text, patterns, imported meshes. It checks every part (watertight, manifold, wall
thickness, contacts between parts), renders studio previews without a GPU, draws dimensioned
blueprints, and exports for the web, for CAD and for 3D printing. Everything runs on the
machine; nothing needs the network.

There is no window: Sculta has no interface of its own, and this package adds none. The
agent writes a script, builds it, and looks at the render and the blueprint it asked for.

## Get it

```sh
clatch install ./com.arfium.sculta-macos-arm64.clapp
sculta help
```

## The verbs

`sculta help` is the agent's whole manual: the launcher's part, then the usage each of
Sculta's programs prints itself. Every verb is its own grant in Clatch. Each one runs one of
upstream's programs untouched, so every flag, message and exit code is Sculta's (0 ok, 1
script/I/O/export error, 2 bad usage, 3 strict manifold check failed).

| verb | upstream | |
|---|---|---|
| `sculta eval [file\|-]` | `sculta eval` | build a script; `--out` (`.glb .step .3mf .stl .obj .blend`), `--render`, `--draw`, `--view`, `--size`, `--scene`, `--strict`, `--critique`, `--profile`, `--unit`, `--json`, `--no-fs`, `--allow-import-dir`, `--dialect` |
| `sculta lint [file\|-]` | `sculta lint` | geometric lint and assembly contact graph; `--profile general\|mechanical\|print`, `--contact-tolerance`, `--report-disjoint` |
| `sculta render --out PNG` | `sculta render` | studio preview, `--view quad\|front\|back\|right\|left\|top\|iso`, `--size` |
| `sculta draw --out SVG` | `sculta draw` | three-view dimensioned blueprint |
| `sculta inspect <mesh>` | `sculta inspect` | a `.glb`/`.obj`/`.stl` file's invariants and features; `--unit`, `--yup`/`--no-yup` |
| `sculta spec` | `sculta spec` | the Sculta-Pipe spec; `--topic deform\|curves\|uv\|remesh\|scene`, `--gbnf`, `--dialect` |
| `sculta version` | `sculta version` | the engine's version |
| `sculta mcp` | `sculta-mcp` | a stdio MCP server — `eval`, `inspect`, `tx`, `export` — on one model that lives as long as the process (`{"command": "sculta", "args": ["mcp"]}`) |
| `sculta print …` | `sculta-print` | `check` (DFM audit, `--heatmap`, `--detail`), `orient`, `export` (slicer-ready `.3mf`/`.step`), `profiles`, `version`, `--mcp` |
| `sculta cad …` | `sculta-cad` | `inspect-step`, `import-step`, `cnc-check`, `fit` (ISO 286), `hardware`, `params`, `probe`, `--mcp` |
| `sculta server` | `sculta-server` | Sculta's HTTP service on `127.0.0.1:8080` (`--bind`, `--workers`), in the foreground |

### Where the live model went

Sculta 0.1 was a desktop app. Its window held a **live model** that the agent changed with
`open`, `apply`, `inspect`, `tx`, `export`, `status`, `focus` and `close`. Without a window
there is no one to show a live model to, so 0.2 removes those verbs instead of keeping
their state in a file:

- **A model is a script file.** `sculta eval part.sculta --out part.step --render part.png`
  builds it from scratch each time, the same way every time. The file is the state; a copy
  of the file is a checkpoint.
- **A session is `sculta mcp`.** Upstream's own MCP server keeps parts, variables and
  checkpoints between calls (`tx checkpoint`, `rollback`, `undo`, `reset`) for as long as
  the process runs. A file-backed copy of it would be a second, weaker version of the same
  thing.

Each removed verb still answers, exits 2 and names its replacement
(`sculta apply` → `sculta eval <file>` or `sculta mcp`).

### What is not here

- Sculta's WASM build and its npm package (`sculta-3d`) — the same engine, for browsers and
  Node; this package runs it natively.
- `.blend` export needs Blender on the machine (`BLENDER_BIN`, or `blender` on `PATH`);
  the package does not carry it.

## Building

```sh
git clone https://github.com/arfium/sculta-clapp && cd sculta-clapp
npm run verify   # engine → launcher → depot → every verb for real → clatch validate
npm run pack     # com.arfium.sculta-macos-arm64.clapp and its .sha256
```

Sculta lives in `sculta/`, upstream's tree at the commit `package.json` names
(`sculta.commit`), merged in as a subtree; `npm run check` holds the two to each other.

## License

Sculta is GPL-3.0-or-later, © its authors, and ships in this package, which is
GPL-3.0-or-later too ([`LICENSE`](LICENSE)). What else it bundles is
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md). Not made by or affiliated with Sculta's
authors.
