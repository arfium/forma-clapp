# Sculta

[Sculta](https://github.com/wrong-nebula/sculta), a pure-Rust headless 3D modelling engine
built for AI agents, as a desktop app. Sculta builds watertight solids from Sculta-Pipe, a
small declarative language: primitives, booleans, bevels, shells, sweeps, gears, text,
patterns, imported meshes. It checks every part (watertight, manifold, wall thickness,
contacts between parts), renders studio previews without a GPU, draws dimensioned
blueprints, and exports for the web, for CAD and for 3D printing.

The window shows the **live model**: Sculta's own render of what is being built, set on the
window itself in light or dark and as large as the pane allows, its parts, and the view the
person picks; the status bar says in a sentence what last happened. The agent builds that same model with the CLI below, and
each change appears as it lands. Everything runs on the machine; nothing needs the network.

## Get it

```sh
clatch install ./com.arfium.sculta-macos-arm64.clapp
clatch run com.arfium.sculta
```

In the window: **Open…** (⌘O) makes a `.sculta` script or a `.step`/`.stp`/`.glb`/`.obj`/
`.stl` file the live model; **Export…** (⇧⌘E) writes it to `.glb`, `.step`, `.3mf`,
`.stl`, `.obj`, `.svg`, `.png` or `.blend`; **Undo** (⌘Z) steps back; the sidebar shows one
part or the whole model; **View** picks Iso, Four Views, Front, Back, Left, Right or Top.

## The verbs

`sculta help` is the agent's whole manual: this app's part, then the usage each of Sculta's
programs prints itself. Every verb is its own grant in Clatch.

### The live model — what the window shows

The live model is one Sculta session, the one Sculta's MCP server (`sculta-mcp`) keeps: parts,
scalar variables and checkpoints persist between calls. Its four tools are sculta-mcp's own
code, compiled into the app unchanged, so every answer is the one sculta-mcp gives.

| verb | sculta-mcp | |
|---|---|---|
| `sculta open [file]` | — | open the window (started if needed); with a `.sculta`, `.step`, `.stp`, `.glb`, `.obj` or `.stl` file, make that the live model |
| `sculta apply <code\|file\|->` | `eval` | run Sculta-Pipe on the live model. `--no-strict`, `-o/--out PATH` (repeatable), `--scene`, `--part`, `--view`, `--size`, `--json` |
| `sculta inspect` | `inspect` | invariants of the live model; `--part NAME` (CAD facts), `--lint` (full lint and contact graph), `--topic TOPIC` |
| `sculta tx <action> [tag]` | `tx` | `checkpoint`, `rollback`, `undo`, `reset` |
| `sculta export <path>…` | `export` | `.glb .step .3mf .stl .obj .svg .blend .png`; `--scene`, `--part`, `--view`, `--size`, `--json` |
| `sculta mcp` | all four | a stdio MCP server on the live model, for an MCP client (`{"command": "sculta", "args": ["mcp"]}`) |
| `sculta status` | — | parts, unit, revision, the render/export staleness line, and the view and part the person is looking at; exits 1 when the app is not running |
| `sculta focus` · `close` | — | bring the window to the front · quit |

Paths in a live call — `--out`, `export`, and `import("…")` inside code — are read from the
caller's working directory, as they are for `sculta eval`. The window's own render never
marks the model rendered, so the `sync:` line still tells the agent the truth about the
files it wrote. When the person opens a file or undoes a step in the window, the agent is
told (`model.changed`, as context); the agent's own changes signal nothing.

### Sculta's own programs — one-shot, no window

These run upstream's binaries untouched: every flag, message and exit code is Sculta's
(0 ok, 1 script/I/O/export error, 2 bad usage, 3 strict manifold check failed).

| verb | upstream | |
|---|---|---|
| `sculta eval [file\|-]` | `sculta eval` | build a script from scratch; `--out`, `--render`, `--draw`, `--scene`, `--strict`, `--critique`, `--profile`, `--unit`, `--json`, `--no-fs`, `--allow-import-dir`, `--dialect` |
| `sculta lint [file\|-]` | `sculta lint` | geometric lint and assembly contact graph; `--profile general\|mechanical\|print`, `--contact-tolerance`, `--report-disjoint` |
| `sculta render --out PNG` | `sculta render` | studio preview, `--view quad\|front\|back\|right\|left\|top\|iso`, `--size` |
| `sculta draw --out SVG` | `sculta draw` | three-view dimensioned blueprint |
| `sculta inspect <mesh>` | `sculta inspect` | a `.glb`/`.obj`/`.stl` file's invariants and features; `--unit`, `--yup`/`--no-yup` |
| `sculta spec` | `sculta spec` | the Sculta-Pipe spec; `--topic deform\|curves\|uv\|normals\|remesh\|scene`, `--gbnf`, `--dialect` |
| `sculta version` | `sculta version` | the engine's version |
| `sculta print …` | `sculta-print` | `check` (DFM audit, `--heatmap`, `--detail`), `orient`, `export` (slicer-ready `.3mf`/`.step`), `profiles`, `version`, `--mcp` |
| `sculta cad …` | `sculta-cad` | `inspect-step`, `import-step`, `cnc-check`, `fit` (ISO 286), `hardware`, `params`, `probe`, `--mcp` |
| `sculta server` | `sculta-server` | Sculta's HTTP service on `127.0.0.1:8080` (`--bind`, `--workers`), in the foreground |

### What is not here

- Sculta's WASM build and its npm package (`sculta-3d`) — the same engine, for browsers and
  Node; the app runs it natively.
- `.blend` export needs Blender on the machine (`BLENDER_BIN`, or `blender` on `PATH`);
  the app does not carry it.
- The window shows Sculta's studio views; it does not orbit the model freely.

## Building

```sh
git clone --recurse-submodules https://github.com/arfium/sculta-clapp && cd sculta-clapp
npm ci
npm run verify   # engine → app → depot → real commands → clatch validate → round-trip
npm run pack     # com.arfium.sculta-macos-arm64.clapp and its .sha256
```

Sculta lives in `sculta/`, upstream's tree at the commit `package.json` names
(`sculta.commit`), merged in as a subtree; `npm run check` holds the two to each other.

## License

Sculta is GPL-3.0-or-later, © its authors, and is linked into this app, so the app is
GPL-3.0-or-later too ([`LICENSE`](LICENSE)). What else it bundles is
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md). Not made by or affiliated with Sculta's
authors.
