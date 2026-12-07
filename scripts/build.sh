#!/usr/bin/env sh
# `npm run build` — Sculta's five programs, then the launcher, both release builds into the
# one target. Prints the launcher's path; it finds the programs in target/static-release/.
set -eu
. "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)/lib.sh"

"$ROOT/scripts/build-engine.sh" >/dev/null
step "launcher — $(manifest connector.cli) $(manifest version)"
( cd "$ROOT" && CARGO_TARGET_DIR="$TARGET" cargo build --release --locked ) >&2 || fail "cargo build failed"
ok
printf '%s\n' "$TARGET/release/$(manifest connector.cli)$(exe_suffix)"
