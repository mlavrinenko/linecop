#!/usr/bin/env bash
# www/generate.sh — capture live linecop output and derive the doc facts the
# site reads from www/generated/.
#
# Every capture is deterministic: a fixed clock and terminal width, a fixed
# colour choice, and a checked example under examples/, so the same commit
# produces the same files. The recipes rebuild the directory on every run, so
# no capture can drift from the binary.
#
# `just docs::gen` runs this, and every other docs recipe depends on that.
# www/check-examples.py asserts each capture against examples/<name>/.expected/
# before it is emitted, so a behaviour change fails the gate by name.
#
# Docs SSG gotcha (tola): a build-time file read with `read()` or `json()` is
# not tracked as a page dependency, so the site recipes pass `--clean`. Keep a
# new capture under generated/ and read it with `read()`/`json()`, never as an
# asset: `tola validate` flags a missing asset path in an `image()` literal.
set -eo pipefail

# A reader's defaults, not this machine's: the runner pins no-colour and a fixed
# width for the plain captures, and keeps the coloured bytes for the site. The
# fixed clock keeps any date out of a transcript.
export NO_COLOR=1
export COLUMNS=100
export TZ=UTC
export SOURCE_DATE_EPOCH=1704067200

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$SCRIPT_DIR/.." && pwd)"
OUT="$SCRIPT_DIR/generated"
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

# The examples own the commands, the expected output and the exit codes. The
# runner writes both the coloured capture the landing reads and the plain
# sibling the manual reads. It fails before the site is built when a snapshot
# no longer matches.
python3 "$SCRIPT_DIR/check-examples.py" --binary "$BIN" --emit "$OUT"

# The landing quotes the exact config that produced its scan. Copying it here
# keeps the site reading one generated directory.
cp "$REPO/examples/landing/.linecop.yaml" "$OUT/landing.yaml"

# The first JSON row is enough for the manual's field example, and the schema
# excerpt states the version, count and root shape without copying every
# definition into Typst.
jq .[0] "$OUT/scan.json" >"$OUT/json-excerpt.json"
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

# Refuse a capture that names this machine, naming the file and line.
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
