# AGENTS.md — Sculta as a clapp

You are a coding agent in **sculta-clapp**: [Sculta](https://github.com/wrong-nebula/sculta)
(remote `upstream`, push disabled), a pure-Rust 3D modelling engine, run as a Clatch
desktop app. The window shows the live model; the agent's CLI reaches every capability
Sculta has. Built on the [template](https://github.com/arfium/template-clapp) and the
[`clappkit`](clappkit/README.md) submodule. (`CLAUDE.md` points here. `sculta/AGENTS.md` is
upstream's and says how to *use* Sculta; it is not about this repo.)

## Orient

```text
agent ─ sculta open|apply|inspect|tx|export|status|mcp ─▶ ~/.sculta/sculta.sock ─▶ the app
          the app: one sculta-core Scene + sculta-mcp's own handle_tool_call ─▶ the window's render
agent ─ sculta eval|lint|render|draw|inspect <file>|spec|version ─▶ exec <depot>/engine/sculta
agent ─ sculta print … · cad … · server … ─▶ exec engine/sculta-print · sculta-cad · sculta-server
```

| path | what it is |
|---|---|
| `sculta/` | upstream's tree, verbatim, at `package.json` `sculta.commit`. Never edit it |
| `src-tauri/build.rs` | copies sculta-mcp's `main.rs` into OUT_DIR without its `//!` lines and tests, and asserts the handler's signature |
| `src-tauri/src/session.rs` | the live model: that file `include!`d in a module, plus open, the window's frame (from `&Scene`, never marking it rendered) and the person's export (on a clone) |
| `src-tauri/src/stage.rs` | the window's picture: upstream's render with its backdrop, captions and crosshair made transparent (upstream's own formula and colours, recomputed) and cropped to the model; Four Views as four pictures |
| `src-tauri/src/state.rs` | the app's state: the session, how the person looks at it, the status bar's sentence, the one signal — pure, tested |
| `src-tauri/src/cli.rs` | the verbs and `HELP`, the agent's manual |
| `src-tauri/src/depot.rs` · `os.rs` | where the engine programs are · exec and detach, the only OS code |
| `src/` | the window; `bridge.ts` is its only seam |
| `scripts/build-engine.sh` | upstream's four programs from `sculta/`: `--locked`, `static-release` |

## Commands

| | |
|---|---|
| `npm run verify` | **the gate**: engine → app → `pkg/` → Sculta's programs and the live model run for real (own HOME, socket under `/tmp`) → `clatch validate` → round-trip. Opens the window |
| `npm run check` | manifest ⇄ code, store text, `sculta/` = the pinned tree, every upstream verb and MCP tool reachable |
| `npm test` · `npm run typecheck` | Rust tests (the MCP handler runs in them) and the window's error guard · TypeScript |
| `npm run engine` · `npm run build` | the four engine programs · engine + app |
| `npm run pack` | the macOS `.clapp` and its `.sha256` |
| `gh workflow run Windows -R arfium/sculta-clapp --ref stage -f ref=stage` | the Windows `.clapp`, on GitHub's `windows-latest` (this repo is public; win-builder serves private ones). It lands in a draft release: download it, check the sha256, delete the draft. Run it once; a failure goes to the master with its log |

One Cargo target, `src-tauri/target`: the engine builds there too (`static-release/`), and a
dev binary in `target/release` finds it there. Develop against a depot with
`SCULTA_CLAPP_DEPOT=pkg`.

## Follow upstream

Every work turn starts with `git fetch upstream`. Sculta moves fast and tags rarely; follow
`main` when it moves, a release tag when there is one.

1. `git merge -X subtree=sculta <commit>` on `dev`; set `sculta.commit` in `package.json`.
   `npm run check` fails until the two agree and `sculta/` has no local edits.
2. `cargo test` — build.rs refuses a sculta-mcp whose `handle_tool_call`, `tools_schema` or
   `tool_call_content` moved. Follow it in `session.rs`; never patch `sculta/`.
3. `npm run check` names every new upstream verb (sculta-cli's dispatch), sculta-print or
   sculta-cad subcommand, and sculta-mcp tool. Declare it in `clatch.json`, document it in
   `HELP` and README, give an MCP tool its live verb. A new engine program goes in
   `depot::ENGINE`, `build-engine.sh` and `package.sh`.
4. Update the Sculta version in `THIRD_PARTY_NOTICES.md`, bump the app, `npm run verify`.

## Rules

- **Only the person's edit signals.** `model.changed` (context) is raised when the person
  opens a file or undoes in the window; never for an agent's call (`state.rs` holds it in a
  test). Every CLI request carries an `agent` field, `CLATCH_AGENT_ID` or `sculta`.
- **The live verbs say what sculta-mcp says.** Text, errors and `sync:` are upstream's;
  this app only adds `open`, `status`, the window and the person's export.
- **The engine resolves paths against the process cwd.** `session::in_dir` moves it under
  one lock for the call; nothing else in the app may open a relative path.
- A reply is one IPC frame (1 MiB): `sculta mcp` drops inline PNGs past 900 KiB, with a note.
- Never `cargo build --release` on its own: `npm run build`. rustls, never native-tls.
  `pkg/` and `*.clapp` are derived and never committed.
- **The window shows the model, not the studio.** Its pictures are cut out of upstream's
  render (`stage.rs`) so they sit on the pane in light and dark and fill it; the agent's
  renders and exports stay upstream's, untouched. If upstream changes its backdrop,
  caption or crosshair colours, `stage.rs`'s tests fail — follow them there.
- **The status bar speaks to the person.** `state.rs` turns each call into a sentence
  ("Claude added “bracket”."); upstream's line stays in its tooltip.
- The art: `assets/icon.svg` is the icon's source (a machined block with a bore, flat
  isometric, on #111419); `icon.png`, `icon-dock.png` and `src-tauri/icons/icon.ico` come
  from it (`rsvg-convert`, then maps-clapp's `make-ico.py`). The banner is Sculta's own
  renders; `assets/source/banner.json` holds the four parts' code.

## Where the rules are written

[`clappkit/docs/`](clappkit/docs/index.md) owns the format and the wire (`protocol.md` is
normative and wins over this file).

## The family's rules

Every clapp repo keeps these. Each clapp has one owner session that runs its repo; the
master session is the only one that publishes, and the only one that talks to Berkin.

**Branches.** `dev` is where work lands. `stage` is the next release: version bumped in
`clatch.json` and `package.json`, `CHANGELOG.md` entry written, `npm run verify` green, and
a macOS and a Windows `.clapp` built from that commit. `main` is what the store has — it
moves to `stage` only after the master reports the publish. No other long-lived branches,
no CI that starts by itself (`workflow_dispatch` only), no tags on private repos.

**Release.** Both platforms, one version, every time: macOS from `npm run pack`, Windows
from `gh workflow run Windows` on win-builder. Hand the master the two paths and their
sha256. Never run clappfather; publishing is the master's. Once they are sent, `stage` is
frozen until the master answers; more work waits on `dev` for the next version.

**Tests never touch the human's machine.** A window opened to measure or smoke-test runs
with its own `HOME`, so nothing lands in Berkin's settings, recents or recovery files.

**The disk is shared and nearly full.** Once the two `.clapp`s are handed over, delete the
build output that made them — `target/`, `build/`, `pkg/` and anything under `~/.cache/<repo>`.
Keep one Cargo target per repo (no `target-*` copies) and no git worktree that isn't in use.

**Store text.** `description` and `about` in `clatch.json` are for a person deciding whether
to install: what the app does for them and what they need (an account, a sign-in), in plain
words — under 90 and 500 characters. The person is the subject; the agent is the helper,
named at most once. No runtimes, protocols, versions or command names; that is README's.
`npm run check` enforces the length and the words.

**Docs.** These and nothing else, each with one job:

| file | its job |
|---|---|
| `README.md` | the human: what it does, how to get it, the verbs |
| `AGENTS.md` | the agent: orient, commands, rules |
| `CLAUDE.md` | one line pointing at `AGENTS.md` |
| `CHANGELOG.md` | one entry per published version |
| `THIRD_PARTY_NOTICES.md` | what is bundled, under which license |
| `docs/DESIGN.md` | only when there is a window design to keep |

No reports, roadmaps or how-to-update guides: a fact goes in one of these or in a commit
message. A fork leaves upstream's own files as upstream wrote them so merges stay clean,
and follows upstream — when upstream moves, merge it, rerun the gates, release.
