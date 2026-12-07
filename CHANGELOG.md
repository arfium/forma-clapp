# Changelog

[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Pre-1.0, so a minor bump may
break: SemVer 0.x rules. One entry per published version; the Sculta inside each is named.

## [0.2.0] - 2026-12-07

### Changed
- Sculta is a command line now (a clapp:cli), not a desktop app: Sculta has no interface of
  its own, so the window this package added is gone, and with it Tauri, React and clappkit.
  `bin/sculta` is a small launcher that runs Sculta's own programs untouched.
- `sculta mcp` is upstream's `sculta-mcp`, shipped as a fifth program: the same four tools,
  on a model that lives as long as the server process.

- The banner: a gear and a flange in plan, as Sculta draws them, in one grey line.

### Removed
- The window and its live model, and the verbs that drove it: `open`, `apply`, `tx`,
  `export`, `status`, `focus`, `close`, and `inspect` without a file. Each still answers,
  exits 2 and names what to use: `sculta eval <file>` for a model, `sculta mcp` for a session.
- The `model.changed` signal; a clapp:cli has no path back to the agent.

## [0.1.0] - 2026-12-07

### Added
- Sculta (wrong-nebula/sculta `c2d1aa9`, engine 0.4.6 and its rename from Forma) as a
  Clatch app.
- The window: the live model, cut out of Sculta's studio render and filling the pane in
  light and dark; Four Views as four captioned panes; its parts, seven views, Open, Export
  and Undo; a status bar that says in a sentence what last happened.
- The icon and banner: a machined block, and a line-up of parts Sculta made itself.
- The live verbs on that model — `open`, `apply`, `inspect`, `tx`, `export`, `status`,
  `mcp`, `focus`, `close` — answered by sculta-mcp's own handler.
- Sculta's own programs, untouched: `eval`, `lint`, `render`, `draw`, `inspect <file>`,
  `spec`, `version`, `print` (sculta-print), `cad` (sculta-cad), `server` (sculta-server).
- `model.changed` (context) when the person opens a file or undoes in the window.
