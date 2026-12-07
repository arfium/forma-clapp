#!/usr/bin/env sh
# Build Sculta's own programs from the vendored tree — sculta, sculta-print, sculta-cad,
# sculta-server and sculta-mcp, which the launcher runs untouched. Upstream's lockfile
# (--locked) and upstream's distribution profile (static-release: LTO, stripped), into the
# ONE Cargo target this repo keeps. Cargo skips what is current.
#
# Prints the directory the five programs are in.
set -eu
. "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)/lib.sh"

PROGRAMS="sculta sculta-print sculta-cad sculta-server sculta-mcp"
step "engine — Sculta $(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/sculta/Cargo.toml" | head -1) from sculta/"
( cd "$ROOT" && CARGO_TARGET_DIR="$TARGET" cargo build --locked --profile static-release \
  --manifest-path "$ROOT/sculta/Cargo.toml" \
  -p sculta-cli -p sculta-print -p sculta-cad -p sculta-server -p sculta-mcp ) >&2 \
  || fail "the engine did not build — run the cargo command above to see why"
for b in $PROGRAMS; do
  [ -x "$TARGET/static-release/$b$(exe_suffix)" ] || fail "the engine build left no $b"
done
ok "$(cd "$TARGET/static-release" && du -ch $(for b in $PROGRAMS; do printf '%s ' "$b$(exe_suffix)"; done) | tail -1 | awk '{print $1}') in five programs"
printf '%s\n' "$TARGET/static-release"
