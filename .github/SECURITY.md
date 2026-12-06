# Security Policy

An app built from this template opens a user-private socket and speaks the Clatch control
pipe with real permissions on the user's machine. The transport is where security matters,
and it lives in [`clappkit`](https://github.com/arfium/clappkit) rather than here.

## Reporting a vulnerability

**Do not open a public issue.** Use GitHub's private vulnerability reporting:
[Security → Report a vulnerability](https://github.com/arfium/template-clapp/security/advisories/new).

Expect an acknowledgement within 72 hours. Please allow a reasonable window to ship a fix
before publishing details.

## Scope

- The manifest (`clatch.json`) and packaging (`scripts/package.sh`) — what a depot claims
  and what it actually contains.
- This template's own state and CLI (`src-tauri/src/`).

Report against [`clappkit`](https://github.com/arfium/clappkit/security) instead for:

- the GUI↔CLI socket, its directory and file permissions, and the request path (`ipc`);
- the control-pipe handshake and framing (`control`);
- the outbox and quarantine boundary for files (`media`);
- where state is written and how (`paths`, `store`).

Out of scope: the Clatch launcher itself (report to
[arfium/clatch](https://github.com/arfium/clatch/security)) and vendor agent backends
(report to their vendors).

## Supported versions

The latest `0.x`. Pre-1.0, fixes land on `main` and ship in the next release; no backports.
