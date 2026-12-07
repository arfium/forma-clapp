# Changelog

[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Pre-1.0, so a minor bump may
break: SemVer 0.x rules. One entry per published version; the Sculta inside each is named.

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
