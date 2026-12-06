# template-clapp

The blank foundation you fork into a Clatch app.

A clapp has two faces over **one shared state**: a window for the human and a CLI for the
agent. Clatch launches it, gives it an identity and carries its signals — and is blind to
its insides. Keeping the two faces in sync is the app's job, and that is what this template
already does.

Rust + Tauri v2 on the [`clappkit`](clappkit/README.md) submodule, which carries the
transport, the paths, the persistence and the house documents.

## Start

```sh
git clone --recurse-submodules <your fork>
npm install
npm run verify                                   # build → package → validate → round-trip
scripts/rename.sh notes com.acme.notes "Notes"   # make it yours
```

`rename.sh` rewrites the manifest, the Cargo and Tauri config, the scripts and the bin
wrapper. What it leaves is the part only you can write: your state, your verbs, your
window. The checklist is [`clappkit/docs/template.md`](clappkit/docs/template.md).

## The demo

Deliberately tiny, so the wiring is the lesson and not the app:

```sh
clapp state              # message, count, note
clapp set "hello"        # the agent writes…
clapp bump 3             # …and the window updates instantly
clapp say "done"         # leave the human a note
```

Editing in the window emits `changed` (`context` — the agent is told at its next turn); the
**Wake agent** button emits `poke` (`run` — a turn now). **Only user actions signal.** An
agent that heard its own writes would wake itself in a loop.

## Layout

```
├── clatch.json              identity, launch, the connector surface
├── bin/clapp                dev entrypoint; the compiled binary in the depot
├── assets/icon.png          the mark — full-bleed 1024²
├── src-tauri/src/
│   ├── main.rs              role dispatch: `clapp app` vs `clapp <verb>`
│   ├── state.rs           ← your state and its rules
│   ├── cli.rs             ← your verbs, and the agent's only manual
│   └── app.rs               Tauri + control pipe glue
├── src/                   ← the window (React + TS); bridge.ts is the one seam
├── scripts/                 rename · build · package · validate · pack · verify
├── clappkit/                the SDK, the web half, and the house documents
└── AGENTS.md                how an agent works in this repo
```

Push a `v*` tag and the release workflow publishes one `.clapp` per platform, so a fork's
users install with `clatch install <owner>/<repo>` and no source checkout.

## Read next

Everything is in [`clappkit/docs/`](clappkit/docs/); [`index.md`](clappkit/docs/index.md)
says which document answers what.

- [`elements.md`](clappkit/docs/elements.md) — the three types: clapp:app, clapp:cli, skill.
- [`format.md`](clappkit/docs/format.md) — the `.clapp` package and every manifest field.
- [`architecture.md`](clappkit/docs/architecture.md) — the model this template implements.
- [`playbook.md`](clappkit/docs/playbook.md) — rules learned by getting them wrong.

Apache-2.0.
