#!/usr/bin/env sh
# Does this clapp actually work? build → package → `clatch validate` → prove the GUI
# process and the agent CLI round-trip over the app's private socket. One command, one
# PASS/FAIL. Run it before every commit.
#
# The round-trip runs THE BINARY FROM THE DEPOT, not the one in target/release, so
# what is tested is exactly what ships — including, for a clapp that vendors a runtime,
# that the vendored runtime is found where the app looks for it.
#
# It needs a desktop session (a GUI window has to come up), so it is a local dev gate,
# not a CI step. CI builds, packages and validates; a headless box stops at the socket.
set -eu
. "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)/lib.sh"

# ── this clapp ──────────────────────────────────────────────────────────────────
PROBE=status           # a DECLARED, read-only verb — the round-trip probe
QUIT=close             # the DECLARED verb that ends the app

# Real work through the depot's binary, in a workdir and a HOME of its own (so the app's
# socket, ~/.sculta/sculta.sock, is not the person's): Sculta's one-shot programs, then the
# live model with its window. /tmp, not $TMPDIR: a unix socket path has ~104 bytes.
app_checks() {
  W="$(mktemp -d /tmp/fv.XXXXXX)"
  mkdir -p "$W/home"
  f() { (cd "$W" && env HOME="$W/home" CLATCH_STANDALONE=1 "$BIN" "$@"); }
  expect() { # <exit-code> <what> <command…>: the verb must exit with exactly that code
    _want=$1; _what=$2; shift 2
    _got=0; f "$@" >"$W/out" 2>&1 || _got=$?
    [ "$_got" = "$_want" ] || { f close >/dev/null 2>&1 || true
      fail "$_what: \`$CLI $*\` exited $_got, expected $_want:
$(sed 's/^/      /' "$W/out")"; }
  }
  has() { [ -s "$W/$1" ] || fail "$2 did not write $1"; }

  step "Sculta's own programs, through the depot"
  expect 0 "version" version
  grep -q '^sculta ' "$W/out" || fail "\`$CLI version\` is not the engine's"
  expect 0 "spec" spec --topic deform
  expect 0 "grammar" spec --gbnf
  cat > "$W/flange.sculta" <<'SCULTA'
flange = box(4, 2, 0.4)
  | cut(cyl(0.5, 1))
  | cut(cyl(0.25, 1), at=[(-1.4,-0.5,0), (-1.4,0.5,0), (1.4,-0.5,0), (1.4,0.5,0)])
SCULTA
  expect 0 "eval" eval --strict --critique --out flange.glb --render flange.png --draw flange.svg flange.sculta
  has flange.glb eval; has flange.png eval; has flange.svg eval
  expect 0 "eval to STEP" eval --out flange.step flange.sculta
  has flange.step eval
  expect 0 "lint" lint --json flange.sculta
  expect 0 "render" render --view iso --size 256 --out iso.png flange.sculta
  has iso.png render
  expect 0 "draw" draw --out blueprint.svg flange.sculta
  expect 0 "inspect a mesh" inspect flange.glb
  grep -q '^OK' "$W/out" || fail "\`$CLI inspect flange.glb\` printed no OK line"
  expect 2 "a bad flag (upstream's usage exit)" eval --no-such-flag flange.sculta
  expect 0 "print profiles" print profiles --json
  expect 0 "print export" print export flange.glb --out flange.3mf
  has flange.3mf "print export"
  expect 0 "cad fit" cad fit 10 H7 g6
  expect 0 "cad import-step" cad inspect-step flange.step
  expect 0 "server help" server --help
  ok "eval, lint, render, draw, inspect, spec, version, print, cad, server"

  step "the live model, through the window"
  expect 1 "status before the app" status
  grep -q 'not running' "$W/out" || fail "\`$CLI status\` started the app or said: $(cat "$W/out")"
  expect 0 "apply" apply 'units("mm")
base = box(40, 30, 5, z0=0)
pin = cyl(2, 10, z0=5)'
  grep -q '^OK' "$W/out" || fail "apply printed no OK line: $(cat "$W/out")"
  expect 0 "inspect the live model" inspect --part base
  expect 0 "lint the live model" inspect --lint
  expect 0 "export" export --scene assembly.glb preview.png assembly.step
  has assembly.glb export; has preview.png export; has assembly.step export
  expect 0 "checkpoint" tx checkpoint v1
  expect 0 "apply with outputs" apply 'cap = sphere(4, at=(0, 0, 20))' --out cap.stl
  has cap.stl apply
  expect 1 "a failing script" apply 'nope = nosuchop(1)'
  expect 0 "rollback" tx rollback v1
  expect 0 "status" status --json
  grep -q '"running":true' "$W/out" && grep -q '"name":"pin"' "$W/out" && ! grep -q '"name":"cap"' "$W/out" \
    || fail "status after rollback: $(cat "$W/out")"
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
    '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"inspect","arguments":{}}}' >"$W/mcp.in"
  (cd "$W" && env HOME="$W/home" CLATCH_STANDALONE=1 "$BIN" mcp <"$W/mcp.in" >"$W/mcp.out" 2>&1) || fail "mcp: $(cat "$W/mcp.out")"
  grep -q '"id":2' "$W/mcp.out" && grep -q 'base' "$W/mcp.out" || fail "mcp did not answer from the live model: $(cat "$W/mcp.out")"
  expect 0 "open a mesh" open flange.glb
  expect 0 "close" close
  ok "open, apply, inspect, tx, export, status, mcp, close"
  rm -rf "$W"
}

# ── everything below this line is byte-identical in every clapp ──────────────────

CLI="$(manifest connector.cli)" || fail "clatch.json: connector.cli is missing"
# For `app_checks` to use. The round-trip below does NOT need it: the depot manifest
# already spells the host's binary, .exe and all.
EXE="$(exe_suffix)"

# 1. build + assemble. package.sh prints the depot path on stdout and narrates on
#    stderr, so this both runs the build and tells us where the artefact landed.
DIST="$("$ROOT/scripts/package.sh")"
# The depot's OWN manifest, not this repo's: package.sh rewrites connector.cliBin per
# host — on macOS the binary moves into a real .app bundle, so `bin/<cli>` is not where
# it lands. Hardcoding that path made this gate silently unrunnable for every bundled
# app: the probe could never reach a binary that was not there, and the failure read as
# "the app never came up".
BIN="$DIST/$(manifest_path "$DIST/clatch.json" cliBin "$(host_os)")"

app_checks

# 2. the conformance oracle: does the depot satisfy the Clapp Protocol?
step "clatch validate"
if CLATCH="$(find_clatch)"; then
  "$CLATCH" validate "$DIST" >&2 || fail "clatch validate rejected the depot"
  ok
else
  note "clatch not found — skipped. Put it on PATH or set CLATCH_BIN to run the oracle"
fi

# 3. the two surfaces must actually talk. Nothing else in the toolchain checks this:
#    clatch validate reads the manifest, the compiler reads the code, and neither can
#    tell you that `<cli> <verb>` reaches the running window.
step "socket round-trip — agent CLI ⇄ GUI, through the packaged binary"
LOG="${TMPDIR:-/tmp}/$CLI-verify.log"
CLATCH_STANDALONE=1 "$BIN" app >"$LOG" 2>&1 &
PID=$!
OUT=""
i=0
while [ "$i" -lt 100 ]; do
  if OUT="$("$BIN" "$PROBE" 2>&1)"; then break; fi
  OUT=""
  sleep 0.2
  i=$((i + 1))
done
if [ -z "$OUT" ]; then
  kill "$PID" 2>/dev/null || true
  fail "\`$CLI $PROBE\` never reached the app (20s). Tail of $LOG:
$(tail -n 20 "$LOG" 2>/dev/null | sed 's/^/      /')"
fi
printf '%s\n' "$OUT" | sed 's/^/      /' >&2
ok "\`$CLI $PROBE\` answered"

"$BIN" "$QUIT" >/dev/null 2>&1 || true
sleep 0.5
kill "$PID" 2>/dev/null || true

printf '\n✓ PASS — %s builds, packages%s, and its two surfaces talk.\n' \
  "$CLI" "$(find_clatch >/dev/null 2>&1 && printf ', validates' || printf ' (validate skipped)')" >&2
