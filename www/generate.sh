#!/usr/bin/env bash
# www/generate.sh — capture live linecop output and derive the doc facts the
# site reads from www/generated/.
#
# Every capture is deterministic: a fixed clock, a fixed terminal width, no
# colour, and a fixture under www/fixtures/, so the same commit produces the
# same files. The recipes rebuild the directory on every run, so no capture
# can drift from the binary.
#
# `just docs::gen` runs this, and every other docs recipe depends on that.
#
# Docs SSG gotcha (tola): a build-time file read with `read()` or `json()` is
# not tracked as a page dependency, so the site recipes pass `--clean`. Keep a
# new capture under generated/ and read it with `read()`/`json()`, never as an
# asset: `tola validate` flags a missing asset path in an `image()` literal.
set -eo pipefail

# A reader's defaults, not this machine's: no colour and a fixed width make the
# transcript byte-identical, and the fixed clock keeps any date out of it.
export NO_COLOR=1
export COLUMNS=100
export TZ=UTC
export SOURCE_DATE_EPOCH=1704067200

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$SCRIPT_DIR/.." && pwd)"
OUT="$SCRIPT_DIR/generated"
FIX="$SCRIPT_DIR/fixtures/patrol"
BIN="$REPO/target/debug/linecop"

cd "$REPO"

# The debug binary keeps the docs build cheap: every capture here is --version,
# --help, init, schema, a short scan or one explain, and none depends on
# optimisation.
cargo build -q

rm -rf "$OUT"
mkdir -p "$OUT"

"$BIN" --version >"$OUT/version.txt"
"$BIN" --help >"$OUT/help.txt"
"$BIN" schema >"$OUT/schema.json"

# `linecop init` writes .linecop.yaml into the working directory and prints
# where it went; only the file is a capture.
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
(cd "$tmp" && "$BIN" init >/dev/null)
cp "$tmp/.linecop.yaml" "$OUT/init.yaml"

# The fixture runs from its own directory so every path in a capture is
# project-relative. Exit 1 means "files over the limit", the point of the
# captures; anything above that is a real failure.
status=0
(cd "$FIX" && "$BIN" --top 5 --baseline 85 . >"$OUT/scan.txt") || status=$?
[ "$status" -le 1 ] || exit "$status"

status=0
(cd "$FIX" && "$BIN" --top 5 --baseline 85 --format json . >"$OUT/scan.json") || status=$?
[ "$status" -le 1 ] || exit "$status"
jq 'map(.path |= ltrimstr("./"))' "$OUT/scan.json" >"$OUT/scan.json.tmp"
mv "$OUT/scan.json.tmp" "$OUT/scan.json"
jq .[0] "$OUT/scan.json" >"$OUT/json-excerpt.json"

status=0
(cd "$FIX" && "$BIN" --baseline 85 . >"$OUT/baseline.txt") || status=$?
[ "$status" -le 1 ] || exit "$status"

status=0
(cd "$FIX" && "$BIN" --format paths . >"$OUT/paths.txt") || status=$?
[ "$status" -le 1 ] || exit "$status"

(cd "$FIX" && "$BIN" explain src/checkout.rs >"$OUT/explain.txt")

# A stated excerpt of the generated schema is a capture too: the page links to
# the real file and shows the version, count and root shape without copying
# every definition into Typst.
jq '{
  "$schema": .["$schema"],
  title: .title,
  description: .description,
  type: .type,
  properties: {
    version: .properties.version,
    count: .properties.count,
    root: .properties.root
  },
  "$defs": { Count: .["$defs"].Count }
}' "$OUT/schema.json" >"$OUT/schema-excerpt.json"

# A capture shows what any reader's linecop prints, never a path on this
# machine: cut the leading ./ the scan adds.
sed -i 's|^\./||; s| \./| |g' "$OUT/scan.txt" "$OUT/baseline.txt" "$OUT/paths.txt" "$OUT/explain.txt"

# And refuse a capture that still names this machine, naming the file and line.
needles=()
for dir in "$HOME" "$REPO"; do
  case "$dir" in "" | /) ;; *) needles+=(-e "$dir") ;; esac
done
if [ "${#needles[@]}" -gt 0 ] && (cd "$SCRIPT_DIR" && grep -rnIF "${needles[@]}" generated) >&2; then
  echo "generate.sh: a capture above names this machine's \$HOME or repo root" >&2
  exit 1
fi

# The derived facts land inside the same run, so a page never reads a capture
# directory that exists without its facts.
bash "$SCRIPT_DIR/generate-facts.sh"
