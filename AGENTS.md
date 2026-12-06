# AGENTS.md — building a Clatch app from this template

You are a coding agent in a **clapp** repo: one binary with two roles over one state — a
Tauri window for the human, a CLI for the agent. The transport is finished; you write the
app. (`CLAUDE.md` points here.)

## Orient

- Rust + Tauri v2 on the [`clappkit`](clappkit/README.md) submodule. `clapp app` is the
  window Clatch launches; `clapp <verb>` is the agent's CLI. No TCP port.
- Two channels, both clappkit's: the app's own GUI↔CLI socket, and the Clatch control
  pipe. Wired and done.
- The demo is deliberately tiny — a shared `message` and `count` — so the wiring is the
  lesson, not the app.

## Commands

| | |
|---|---|
| `npm run dev` | the window, hot-reloaded |
| `npm run build` | the shippable binary — frontend embedded, never `cargo build` |
| `npm test` · `npm run typecheck` · `npm run check` | Rust tests · TypeScript · manifest agrees with the code |
| **`npm run verify`** | **the gate**: build → package → validate → CLI ⇄ GUI round-trip |
| `npm run package` · `npm run pack` | assemble `pkg/` · zip it into a `.clapp` |
| `scripts/rename.sh <cli> <id> "<Name>"` | fork this template into your app |

Clone with `--recurse-submodules`, or the clappkit half is missing and nothing builds.

## What to replace

| file | what it is |
|---|---|
| `src-tauri/src/state.rs` | your state and its rules — both surfaces call these methods |
| `src-tauri/src/cli.rs` | your verbs, and the help that is the agent's only manual |
| `src/` | the window; talk to the core through `bridge.ts` and nothing else |
| `clatch.json` | identity, declared verbs, declared signals |

Leave `clappkit` alone, and leave `src-tauri/src/app.rs` mostly alone — it is glue.

## The contract you must keep

- `connector.cli` is **mandatory**. Every verb in `connector.commands` becomes its own
  grant, and `clapp -h` must document exactly those verbs — a verb missing from the help
  does not exist as far as an agent is concerned.
- `connector.signals` declares `{id, type}`; the declaration is the authority and Clatch
  drops a signal whose type disagrees.
- **Only user actions signal.** The agent already knows its own writes; echoing them back
  wakes it in a loop. `state.rs` enforces this and a test holds it.
- `clatch validate` reads the manifest and nothing reads your code. `npm run verify` is
  what closes that gap — run it before you call anything done.

## Where the rules are written

- [`clappkit/docs/protocol.md`](clappkit/docs/protocol.md) — **the Clapp Protocol.**
  Normative. It wins over everything else, including this file.
- [`clappkit/docs/architecture.md`](clappkit/docs/architecture.md) — the model.
- [`clappkit/docs/template.md`](clappkit/docs/template.md) — the fork checklist.
- [`clappkit/docs/elements.md`](clappkit/docs/elements.md) — the three types: clapp:app, clapp:cli, skill.
- [`clappkit/docs/format.md`](clappkit/docs/format.md) — the `.clapp` package and every manifest field.
- [`clappkit/docs/icons.md`](clappkit/docs/icons.md) · [`clappkit/docs/playbook.md`](clappkit/docs/playbook.md)
  — the house standards. Publishing to the marketplace is clatch-server's `docs/publishing.md`.

## House rules

- A comment answers *why*, in a line or two. Anything wanting a paragraph is a document.
- Never `cargo build --release` on its own: without Tauri's `custom-protocol` feature the
  window opens white. `npm run build`.
- `cargo build` cannot see `#[cfg(test)]`. Run `cargo test` before believing anything.
- rustls, never native-tls. `pkg/` and `*.clapp` are derived and never committed.
