#!/usr/bin/env sh
# Does this clapp actually work? build → package → every verb through the PACKAGED launcher
# → `clatch validate`. One command, one PASS/FAIL. Run it before every commit.
#
# What runs is the launcher in pkg/bin/, not the one in target/release: what is tested is
# exactly what ships, including that the launcher finds engine/ beside it. A clapp:cli has
# no window, so nothing here needs a desktop session.
set -eu
. "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)/lib.sh"

CLI="$(manifest connector.cli)" || fail "clatch.json: connector.cli is missing"
DIST="$("$ROOT/scripts/package.sh")"
BIN="$DIST/bin/$CLI$(exe_suffix)"

# A workdir and a HOME of its own, so nothing lands in the person's.
W="$(mktemp -d "${TMPDIR:-/tmp}/sculta-verify.XXXXXX")"
mkdir -p "$W/home"
f() { (cd "$W" && env HOME="$W/home" "$BIN" "$@"); }
expect() { # <exit-code> <what> <command…>: the verb must exit with exactly that code
  _want=$1; _what=$2; shift 2
  _got=0; f "$@" >"$W/out" 2>&1 || _got=$?
  [ "$_got" = "$_want" ] || fail "$_what: \`$CLI $*\` exited $_got, expected $_want:
$(sed 's/^/      /' "$W/out")"
}
has() { [ -s "$W/$1" ] || fail "$2 did not write $1"; }

step "the manual"
expect 0 "help" help
for v in $(node -e 'for (const c of JSON.parse(require("fs").readFileSync(process.argv[1], "utf8")).connector.commands) console.log(c.name)' "$ROOT/clatch.json"); do
  grep -q "^  $CLI $v\b" "$W/out" || fail "\`$CLI help\` does not document $v"
done
grep -q -- '-------- sculta-print --help' "$W/out" || fail "\`$CLI help\` did not print the programs' own usage"
ok "every declared verb, then each program's own usage"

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
expect 0 "lint" lint --json --profile print flange.sculta
expect 0 "render" render --view iso --size 256 --out iso.png flange.sculta
has iso.png render
expect 0 "draw" draw --out blueprint.svg flange.sculta
expect 0 "inspect a mesh" inspect flange.glb
grep -q '^OK' "$W/out" || fail "\`$CLI inspect flange.glb\` printed no OK line"
expect 2 "a bad flag (upstream's usage exit)" eval --no-such-flag flange.sculta
printf 'bad = nosuchop(1)\n' > "$W/bad.sculta"
expect 1 "a failing script" eval bad.sculta
expect 0 "print profiles" print profiles --json
expect 0 "print export" print export flange.glb --out flange.3mf
has flange.3mf "print export"
expect 0 "cad fit" cad fit 10 H7 g6
expect 0 "cad inspect-step" cad inspect-step flange.step
expect 0 "server help" server --help
ok "eval, lint, render, draw, inspect, spec, version, print, cad, server"

step "a session: sculta mcp keeps the model between calls"
printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"eval","arguments":{"code":"base = box(4, 3, 0.5)"}}}' \
  '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"tx","arguments":{"action":"checkpoint","tag":"v1"}}}' \
  '{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"inspect","arguments":{}}}' \
  '{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"export","arguments":{"paths":["base.stl"]}}}' >"$W/mcp.in"
(cd "$W" && env HOME="$W/home" "$BIN" mcp <"$W/mcp.in" >"$W/mcp.out" 2>"$W/mcp.err") || fail "mcp: $(cat "$W/mcp.err")"
grep '"id":4' "$W/mcp.out" | grep -q 'base' || fail "mcp did not keep the model between calls:
$(sed 's/^/      /' "$W/mcp.out")"
has base.stl "mcp export"
ok "eval, tx, inspect and export on one model"

step "the window's verbs are gone, and say what to use"
for v in open apply tx export status focus close; do
  expect 2 "$v" "$v"
  grep -q "^$CLI $v: " "$W/out" || fail "\`$CLI $v\` did not say what to do instead: $(cat "$W/out")"
done
ok "open, apply, tx, export, status, focus, close"
rm -rf "$W"

step "clatch validate"
if CLATCH="$(find_clatch)"; then
  "$CLATCH" validate "$DIST" >&2 || fail "clatch validate rejected the depot"
  ok
else
  note "clatch not found — skipped. Put it on PATH or set CLATCH_BIN to run the oracle"
fi

printf '\n✓ PASS — %s builds, packages%s, and every verb reaches Sculta.\n' \
  "$CLI" "$(find_clatch >/dev/null 2>&1 && printf ', validates' || printf ' (validate skipped)')" >&2
