# AGENTS.md — Sculta as a clapp:cli

You are a coding agent in **sculta-clapp**: [Sculta](https://github.com/wrong-nebula/sculta)
(remote `upstream`, push disabled), a pure-Rust 3D modelling engine, packaged for Clatch as
a **clapp:cli** — a launcher in front of Sculta's own programs. No window, no control pipe,
no signals; the type forbids all three. (`CLAUDE.md` points here. `sculta/AGENTS.md` is
upstream's and says how to *use* Sculta; it is not about this repo.)

## Orient

```text
agent ─ sculta eval|lint|render|draw|inspect|spec|version ─▶ exec <depot>/engine/sculta
agent ─ sculta mcp ─▶ exec engine/sculta-mcp   (stdio; the model lives as long as the process)
agent ─ sculta print … · cad … · server … ─▶ exec engine/sculta-print · sculta-cad · sculta-server
```

| path | what it is |
|---|---|
| `sculta/` | upstream's tree, verbatim, at `package.json` `sculta.commit`. Never edit it |
| `src/main.rs` | the launcher: `HELP` (the agent's manual), `route` (verb → program), the depot lookup, exec. Standard library only |
| `bin/sculta` | the dev entrypoint `connector.cliBin` names; in a depot, the launcher itself |
| `scripts/build-engine.sh` | upstream's five programs from `sculta/`: `--locked`, `static-release` |
| `scripts/lib.sh` | this repo's own helpers — not the template's, which builds a window |
| `assets/` | `icon.svg` is the icon's source; `icon.png` comes from it (`rsvg-convert -w 1024`). `banner.png` is `npm run banner` (scripts/banner.py): the top views of `source/gear.sculta` and `source/flange.sculta` from Sculta's own `draw`, in one grey line |

## Commands

| | |
|---|---|
| `npm run verify` | **the gate**: engine → launcher → `pkg/` → every verb through the packaged launcher (own workdir and HOME), an MCP session, the removed verbs' answers → `clatch validate` |
| `npm run check` | manifest ⇄ launcher, store text, pictures, `sculta/` = the pinned tree, every upstream verb, subcommand and MCP tool reachable |
| `npm test` | the launcher's routing |
| `npm run engine` · `npm run build` | the five programs · programs + launcher |
| `npm run pack` | the macOS `.clapp` and its `.sha256` |
| `gh workflow run Windows -R arfium/sculta-clapp --ref stage -f ref=stage` | the Windows `.clapp`, on GitHub's `windows-latest` (this repo is public; win-builder serves private ones). It lands in a draft release: download it, check the sha256, delete the draft. Run it once; a failure goes to the master with its log |

One Cargo target, `target/`: the launcher in `release/`, Sculta's programs in
`static-release/`, where a dev launcher finds them. Develop against a depot with
`SCULTA_CLAPP_DEPOT=pkg`.

## Follow upstream

Every work turn starts with `git fetch upstream`. Sculta moves fast and tags rarely; follow
`main` when it moves, a release tag when there is one.

1. On `dev`: `git merge -s ours --no-commit upstream/main`, `git rm -r -q sculta`,
   `git read-tree --prefix=sculta/ -u upstream/main`, commit; set `sculta.commit` in
   `package.json`. `npm run check` fails until the two agree and `sculta/` has no local edits.
2. `npm run check` names every new upstream verb (sculta-cli's dispatch), sculta-print or
   sculta-cad subcommand, and sculta-mcp tool. Declare a verb in `clatch.json`, route it in
   `src/main.rs`, document it in `HELP` and README. A new program goes in `route`,
   `build-engine.sh` and `package.sh`.
3. Update the Sculta version in `THIRD_PARTY_NOTICES.md`, bump the package, `npm run verify`.

## Rules

- **Every answer is upstream's.** The launcher parses nothing it passes on: it picks a
  program and becomes it (exec on unix; on Windows it waits and passes the exit code on).
  Its own words are `HELP` and the sentences for unknown and removed verbs, which exit 2.
- **The removed verbs keep answering.** `open`, `apply`, `tx`, `export`, `status`, `focus`
  and `close` were 0.1's window verbs; each names its replacement (`GONE` in `main.rs`).
  README § Where the live model went says why there is no file-backed live model.
- `sculta mcp` is upstream's `sculta-mcp` and has no `--help`: it is a server and waits on
  stdin, so `sculta help` never runs it.
- `pkg/`, `target/` and `*.clapp` are derived and never committed.
- The banner is the one Berkin chose from a contact sheet (plan views, 2026-12-07). Rebuild it
  with `npm run banner` after an upstream merge; a new picture goes back to him first.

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
