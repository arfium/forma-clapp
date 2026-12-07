# Forma

[Forma](https://github.com/wrong-nebula/forma), a pure-Rust headless 3D modelling engine
built for AI agents, as a desktop app. Forma builds watertight solids from Forma-Pipe, a
small declarative language: primitives, booleans, bevels, shells, sweeps, gears, text,
patterns, imported meshes. It checks every part (watertight, manifold, wall thickness,
contacts between parts), renders studio previews without a GPU, draws dimensioned
blueprints, and exports for the web, for CAD and for 3D printing.

The window shows the **live model**: Forma's own render of what is being built, its parts,
and the view the person picks. The agent builds that same model with the CLI below, and
each change appears as it lands. Everything runs on the machine; nothing needs the network.

## Get it

```sh
clatch install ./com.arfium.forma-macos-arm64.clapp
clatch run com.arfium.forma
```

In the window: **Open…** (⌘O) makes a `.forma` script or a `.step`/`.stp`/`.glb`/`.obj`/
`.stl` file the live model; **Export…** (⇧⌘E) writes it to `.glb`, `.step`, `.3mf`,
`.stl`, `.obj`, `.svg`, `.png` or `.blend`; **Undo** (⌘Z) steps back; the sidebar shows one
part or the whole model; **View** picks Iso, Four Views, Front, Back, Left, Right or Top.

## The verbs

`forma help` is the agent's whole manual: this app's part, then the usage each of Forma's
programs prints itself. Every verb is its own grant in Clatch.

### The live model — what the window shows

The live model is one Forma session, the one Forma's MCP server (`forma-mcp`) keeps: parts,
scalar variables and checkpoints persist between calls. Its four tools are forma-mcp's own
code, compiled into the app unchanged, so every answer is the one forma-mcp gives.

| verb | forma-mcp | |
|---|---|---|
| `forma open [file]` | — | open the window (started if needed); with a `.forma`, `.step`, `.stp`, `.glb`, `.obj` or `.stl` file, make that the live model |
| `forma apply <code\|file\|->` | `eval` | run Forma-Pipe on the live model. `--no-strict`, `-o/--out PATH` (repeatable), `--scene`, `--part`, `--view`, `--size`, `--json` |
| `forma inspect` | `inspect` | invariants of the live model; `--part NAME` (CAD facts), `--lint` (full lint and contact graph), `--topic TOPIC` |
| `forma tx <action> [tag]` | `tx` | `checkpoint`, `rollback`, `undo`, `reset` |
| `forma export <path>…` | `export` | `.glb .step .3mf .stl .obj .svg .blend .png`; `--scene`, `--part`, `--view`, `--size`, `--json` |
| `forma mcp` | all four | a stdio MCP server on the live model, for an MCP client (`{"command": "forma", "args": ["mcp"]}`) |
| `forma status` | — | parts, unit, revision, the render/export staleness line, and the view and part the person is looking at; exits 1 when the app is not running |
| `forma focus` · `close` | — | bring the window to the front · quit |

Paths in a live call — `--out`, `export`, and `import("…")` inside code — are read from the
caller's working directory, as they are for `forma eval`. The window's own render never
marks the model rendered, so the `sync:` line still tells the agent the truth about the
files it wrote. When the person opens a file or undoes a step in the window, the agent is
told (`model.changed`, as context); the agent's own changes signal nothing.

### Forma's own programs — one-shot, no window

These run upstream's binaries untouched: every flag, message and exit code is Forma's
(0 ok, 1 script/I/O/export error, 2 bad usage, 3 strict manifold check failed).

| verb | upstream | |
|---|---|---|
| `forma eval [file\|-]` | `forma eval` | build a script from scratch; `--out`, `--render`, `--draw`, `--scene`, `--strict`, `--critique`, `--unit`, `--json`, `--no-fs`, `--allow-import-dir`, `--dialect` |
| `forma lint [file\|-]` | `forma lint` | geometric lint and assembly contact graph; `--contact-tolerance`, `--report-disjoint` |
| `forma render --out PNG` | `forma render` | studio preview, `--view quad\|front\|back\|right\|left\|top\|iso`, `--size` |
| `forma draw --out SVG` | `forma draw` | three-view dimensioned blueprint |
| `forma inspect <mesh>` | `forma inspect` | a `.glb`/`.obj`/`.stl` file's invariants and features; `--unit`, `--yup`/`--no-yup` |
| `forma spec` | `forma spec` | the Forma-Pipe spec; `--topic deform\|curves\|uv\|normals\|remesh\|scene`, `--gbnf`, `--dialect` |
| `forma version` | `forma version` | the engine's version |
| `forma print …` | `forma-print` | `check` (DFM audit, `--heatmap`), `orient`, `export` (slicer-ready `.3mf`/`.step`), `profiles`, `version`, `--mcp` |
| `forma cad …` | `forma-cad` | `inspect-step`, `import-step`, `cnc-check`, `fit` (ISO 286), `hardware`, `params`, `probe`, `--mcp` |
| `forma server` | `forma-server` | Forma's HTTP service on `127.0.0.1:8080` (`--bind`, `--workers`), in the foreground |

### What is not here

- Forma's WASM build and its npm package (`forma-3d`) — the same engine, for browsers and
  Node; the app runs it natively.
- `.blend` export needs Blender on the machine (`BLENDER_BIN`, or `blender` on `PATH`);
  the app does not carry it.
- The window shows Forma's studio views; it does not orbit the model freely.

## Building

```sh
git clone --recurse-submodules https://github.com/arfium/forma-clapp && cd forma-clapp
npm ci
npm run verify   # engine → app → depot → real commands → clatch validate → round-trip
npm run pack     # com.arfium.forma-macos-arm64.clapp and its .sha256
```

Forma lives in `forma/`, upstream's tree at the commit `package.json` names
(`forma.commit`), merged in as a subtree; `npm run check` holds the two to each other.

## License

Forma is GPL-3.0-or-later, © its authors, and is linked into this app, so the app is
GPL-3.0-or-later too ([`LICENSE`](LICENSE)). What else it bundles is
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md). Not made by or affiliated with Forma's
authors.
