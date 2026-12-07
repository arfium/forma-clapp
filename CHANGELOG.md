# Changelog

[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Pre-1.0, so a minor bump may
break: SemVer 0.x rules. One entry per published version; the Forma inside each is named.

## [0.1.0] - 2026-12-07

### Added
- Forma (wrong-nebula/forma `089f2df`, engine 0.4.5 with forma-cad) as a Clatch app.
- The window: the live model in Forma's studio render, its parts, seven views, Open,
  Export and Undo; light and dark.
- The live verbs on that model — `open`, `apply`, `inspect`, `tx`, `export`, `status`,
  `mcp`, `focus`, `close` — answered by forma-mcp's own handler.
- Forma's own programs, untouched: `eval`, `lint`, `render`, `draw`, `inspect <file>`,
  `spec`, `version`, `print` (forma-print), `cad` (forma-cad), `server` (forma-server).
- `model.changed` (context) when the person opens a file or undoes in the window.
