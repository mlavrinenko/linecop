#!/usr/bin/env bash
# docs/generate-md.sh — render the docs/src/**/*.typ sources to the Markdown
# files each one declares, with typlite.
#
# A source carries a `<linecop-md>` metadata block naming its output path and,
# optionally, the YAML frontmatter to put above the body:
#
#   #metadata((
#     output: "README.md",
#     frontmatter: (title: "linecop"),
#   )) <linecop-md>
#
# This script never hardcodes which source goes where: it globs docs/src,
# queries the block of every source, and writes there. A source without a
# block (docs/src/lib.typ, or any helper module) is skipped, so adding a
# source needs no change here.
#
# `typst query` is the read-back tool because a source may compute the value,
# and only evaluating it tells the truth. `--target html --features html`
# matches the export path the sources are written for.
#
# Typlite maps `=` to `##` and has no way back to `#`, so a document title
# goes through `html.elem("h1")` at line 1 and this script demotes that one
# whole-line <h1> back to an ATX heading.
set -eo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$SCRIPT_DIR/.." && pwd)"
# Where rendered outputs land. `just docs::md-check` passes a temp directory so
# it can diff a fresh render against the committed tree without writing into
# it.
OUT_ROOT="${1:-$REPO}"

cd "$REPO"

# shellcheck disable=SC2016 # the backticks are literal Markdown, not a command
BANNER_TMPL='<!-- Generated from %s by `just docs md`. Do not edit; edit the source. -->'

shopt -s globstar nullglob
err="$(mktemp)"
trap 'rm -f "$err"' EXIT

for src in docs/src/**/*.typ; do
  [ "$(basename "$src")" = "lib.typ" ] && continue

  if ! matches="$(typst query --root "$REPO" --target html --features html \
      "$src" '<linecop-md>' --field value 2>"$err")"; then
    echo "docs/generate-md.sh: typst query failed on $src:" >&2
    cat "$err" >&2
    exit 1
  fi
  n="$(jq 'length' <<<"$matches")"
  [ "$n" -eq 0 ] && continue
  if [ "$n" -gt 1 ]; then
    echo "docs/generate-md.sh: $src carries $n <linecop-md> blocks, want at most 1" >&2
    exit 1
  fi

  meta="$(jq '.[0]' <<<"$matches")"
  output="$(jq -r '.output' <<<"$meta")"
  dest="$OUT_ROOT/$output"
  mkdir -p "$(dirname "$dest")"

  body="$(mktemp)"
  typlite --root "$REPO" "$src" "$body"

  # Demote the line-1 document title to an ATX h1. Anchored and
  # attribute-free on purpose: only a whole line that is exactly
  # <h1>...</h1> converts, and nested tags keep their HTML form.
  sed -i -E '1s|^<h1>([^<>]*)</h1>$|# \1|' "$body"
  {
    if jq -e '.frontmatter != null' <<<"$meta" >/dev/null; then
      echo "---"
      jq '.frontmatter' <<<"$meta" | yq --yaml-output '.'
      echo "---"
    fi
    # shellcheck disable=SC2059 # BANNER_TMPL is a fixed, script-local format
    printf "$BANNER_TMPL\n" "$src"
    echo
    cat "$body"
  } >"$dest"
  rm -f "$body"

  # `just docs::md-check` diffs each of these against the committed file.
  printf '%s\n' "$output"
done
