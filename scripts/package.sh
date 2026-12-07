#!/usr/bin/env sh
# Assemble the Clatch DEPOT — the folder `clatch validate`, `clatch install` and
# `clatch pack` consume:
#
#   <depot>/clatch.json              the manifest (cliBin gains .exe on Windows)
#   <depot>/bin/sculta[.exe]         the launcher
#   <depot>/engine/<program>[.exe]   Sculta's five programs, upstream's, untouched
#   <depot>/assets/…                 the pictures clatch.json declares
#   <depot>/THIRD_PARTY_NOTICES.md
#
# Prints exactly ONE line on stdout — the depot path — and every other word on stderr, so
#   clatch validate "$(npm run -s package)"
# is legal. Runs under macOS sh and Windows' Git Bash alike.
set -eu
. "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)/lib.sh"

EXE="$(exe_suffix)"
CLI="$(manifest connector.cli)" || fail "clatch.json: connector.cli is missing"
ID="$(manifest id)"             || fail "clatch.json: id is missing"
VERSION="$(manifest version)"   || fail "clatch.json: version is missing"
DIST="$ROOT/pkg"

step "build — $ID $VERSION ($(host_os)/$(uname -m))"
BIN="$("$ROOT/scripts/build.sh")" || fail "the build failed — run scripts/build.sh to see why"
ENGINE="$TARGET/static-release"
[ -f "$BIN" ] || fail "the build produced no launcher at $BIN"

step "assemble pkg/"
rm -rf "$DIST"
mkdir -p "$DIST/bin" "$DIST/engine"
cp "$BIN" "$DIST/bin/$CLI$EXE"
for b in sculta sculta-print sculta-cad sculta-server sculta-mcp; do
  cp "$ENGINE/$b$EXE" "$DIST/engine/$b$EXE"
done
[ -n "$EXE" ] || chmod +x "$DIST/bin/$CLI" "$DIST"/engine/*

manifest_assets | while IFS= read -r asset; do
  [ -n "$asset" ] || continue
  [ -f "$ROOT/$asset" ] || fail "clatch.json declares $asset, which is not in this repo"
  mkdir -p "$DIST/$(dirname -- "$asset")"
  cp "$ROOT/$asset" "$DIST/$asset"
done
cp "$ROOT/THIRD_PARTY_NOTICES.md" "$DIST/THIRD_PARTY_NOTICES.md"

# connector.cliBin is one string with no per-OS form, and Windows will not run an
# extensionless image, so the DEPOT copy names the .exe. The repo copy stays POSIX.
node -e '
  const fs = require("fs");
  const [src, dst, bin] = process.argv.slice(1);
  const m = JSON.parse(fs.readFileSync(src, "utf8"));
  m.connector.cliBin = bin;
  fs.writeFileSync(dst, JSON.stringify(m, null, 2) + "\n");
' "$ROOT/clatch.json" "$DIST/clatch.json" "bin/$CLI$EXE"
ok "$(du -sh "$DIST" | awk '{print $1}')"

step "self-check"
[ -x "$DIST/bin/$CLI$EXE" ] || fail "pkg/bin/$CLI$EXE is missing or not executable"
"$DIST/bin/$CLI$EXE" version >/dev/null 2>&1 || fail "the packaged launcher does not reach the engine"
ok "the packaged launcher runs and finds engine/"

printf '%s\n' "$DIST"
