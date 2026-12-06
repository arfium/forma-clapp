#!/usr/bin/env sh
# Fork this template into your own app, in one command.
#
#   scripts/rename.sh <cli> <id> "<Display Name>" [monogram]
#   e.g. scripts/rename.sh notes com.acme.notes "Notes"
#
# It rewrites clatch.json, package.json, the Cargo manifests, tauri.conf.json and the
# scripts, and renames the bin wrapper. It does NOT touch your prose, your signals or
# your logic — that is what you write next.
set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
cd "$ROOT"

CLI="${1:-}"; ID="${2:-}"; NAME="${3:-}"
MONO="${4:-$(printf %s "$CLI" | cut -c1 | tr '[:lower:]' '[:upper:]')}"

die() { printf '%s\n' "$1" >&2; exit 1; }
usage() {
  printf '%s\n' 'usage: scripts/rename.sh <cli> <id> "<Display Name>" [monogram]' >&2
  printf '%s\n' '  e.g. scripts/rename.sh notes com.acme.notes "Notes"' >&2
  exit 1
}
[ -n "$CLI" ] && [ -n "$ID" ] && [ -n "$NAME" ] || usage

printf %s "$CLI" | grep -Eq '^[a-z][a-z0-9]*$' \
  || die "cli must be a lowercase word (letters/digits): got '$CLI'"
printf %s "$ID" | grep -Eq '^[A-Za-z0-9][A-Za-z0-9._-]*$' && ! printf %s "$ID" | grep -q '\.\.' \
  || die "id must be reverse-DNS safe, no '..' (e.g. com.acme.notes): got '$ID'"

# The manifest is the single source of identity — there is no second copy in the code.
[ -f clatch.json ] || die "clatch.json not found — run this from a forma"
OLDCLI="$(sed -n 's/.*"cli": *"\([a-z0-9]*\)".*/\1/p' clatch.json | head -1)"
OLDID="$(sed -n 's/.*"id": *"\([A-Za-z0-9._-]*\)".*/\1/p' clatch.json | head -1)"
OLDNAME="$(sed -n 's/.*"name": *"\([^"]*\)".*/\1/p' clatch.json | head -1)"
[ -n "$OLDCLI" ] && [ -n "$OLDID" ] && [ -n "$OLDNAME" ] || die "could not read current name/id/cli"
[ "$OLDCLI" = "$CLI" ] && { printf 'already named "%s" — nothing to do\n' "$CLI"; exit 0; }

printf 'fork: %s (%s) → %s (%s)  [%s, monogram %s]\n' "$OLDCLI" "$OLDID" "$CLI" "$ID" "$NAME" "$MONO"

mv_() { if git mv "$1" "$2" 2>/dev/null; then :; else mv "$1" "$2"; fi; }
mv_ "bin/$OLDCLI" "bin/$CLI"

# Text files only (never assets — perl -pi would corrupt a PNG).
FILES="clatch.json package.json src-tauri/Cargo.toml src-tauri/tauri.conf.json bin/$CLI index.html"
FILES="$FILES $(find src-tauri/src src scripts -type f \( -name '*.rs' -o -name '*.ts' -o -name '*.tsx' -o -name '*.sh' \))"

# The manifest is held out of the CLI-word pass and set field by field below. This
# template's own cli is `forma`, so a blind s/\bclapp\b/$CLI/g over clatch.json also
# rewrote `"type": "forma"` — the element's KIND, which is `forma` for every forma:app and
# has nothing to do with what the CLI is called — into `"type": "notes"`. Every fork ever
# made shipped an invalid type, and no gate caught it until one was added (2026-08-30).
CODE="$(printf '%s\n' $FILES | grep -v '^clatch\.json$' | tr '\n' ' ')"

# Order matters: the id contains the old cli, so replace it first; then the
# display name (capitalized, may sit inside "FormaDev"); then the cli word.
perl -pi -e "s/\Q$OLDID\E/$ID/g"     $FILES
perl -pi -e "s/\Q$OLDNAME\E/$NAME/g" $FILES
perl -pi -e "s/\b\Q$OLDCLI\E\b/$CLI/g" $CODE

# The manifest's cli-derived fields, named rather than matched. `launch.args` and every
# other key are left exactly as they were.
node -e '
  const fs = require("fs");
  const cli = process.argv[1];
  const m = JSON.parse(fs.readFileSync("clatch.json", "utf8"));
  m.connector.cli = cli;
  if (m.connector.cliBin) m.connector.cliBin = `bin/${cli}`;
  for (const os of ["macos", "linux"]) if (m.launch?.[os]) m.launch[os] = `bin/${cli}`;
  if (m.launch?.windows) m.launch.windows = `bin/${cli}.exe`;
  fs.writeFileSync("clatch.json", JSON.stringify(m, null, 2) + "\n");
' "$CLI"

printf 'next: replace assets/icon.png with your own mark (see clappkit/docs/icons.md)\n' >&2

printf '\ndone. leftover mentions of the old name (prose docs — review & edit):\n'
grep -rIn -e "\b$OLDCLI\b" -e "$OLDID" . \
  --exclude-dir=.git --exclude-dir=.build --exclude-dir=dist 2>/dev/null | head -12 \
  || printf '  none\n'

printf '\nnext:\n  1. edit clatch.json (description, about, tags) and the docs for your app\n'
printf '  2. replace the demo in src-tauri/src/state.rs, src-tauri/src/cli.rs and src/\n'
printf '  3. scripts/verify.sh\n'
