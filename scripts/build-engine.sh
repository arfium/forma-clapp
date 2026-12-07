#!/usr/bin/env sh
# Build Sculta's own programs from the vendored tree — sculta, sculta-print, sculta-cad and
# sculta-server, which the one-shot verbs run untouched. Upstream's lockfile (--locked) and
# upstream's distribution profile (static-release: LTO, stripped), into the ONE Cargo
# target this repo keeps, beside the app's own build. Cargo skips what is current.
#
# Prints the directory the four binaries are in.
set -eu
. "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)/lib.sh"

TARGET="${CARGO_TARGET_DIR:-$ROOT/src-tauri/target}"
step "engine — Sculta $(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/sculta/Cargo.toml" | head -1) from sculta/"
CARGO_TARGET_DIR="$TARGET" cargo build --locked --profile static-release \
  --manifest-path "$ROOT/sculta/Cargo.toml" \
  -p sculta-cli -p sculta-print -p sculta-cad -p sculta-server >&2 \
  || fail "the engine did not build — run the cargo command above to see why"
for b in sculta sculta-print sculta-cad sculta-server; do
  [ -x "$TARGET/static-release/$b$(exe_suffix)" ] || fail "the engine build left no $b"
done
ok "$(du -ch "$TARGET/static-release/"sculta*"$(exe_suffix)" 2>/dev/null | tail -1 | awk '{print $1}') in four programs"
printf '%s\n' "$TARGET/static-release"
