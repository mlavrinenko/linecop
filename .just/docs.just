# The docs site, its Markdown renders and the prose gate. A module inherits no
# settings from the root Justfile, so it repeats them and works from the repo
# root.
set quiet
set unstable := true
set working-directory := '..'

[default]
[private]
list:
    @just --list docs

# Capture live linecop output and derive the doc facts
#
# The checked examples run here too, so a capture cannot drift from its
# committed snapshot.
gen:
    bash www/generate.sh

# Run the checked examples and diff their committed snapshots
examples:
    cargo build -q
    python3 www/check-examples.py --binary target/debug/linecop

# Rewrite the example snapshots after an intentional behaviour change
examples-update:
    cargo build -q
    python3 www/check-examples.py --binary target/debug/linecop --update

# Render the docs/src sources to their declared Markdown outputs
md: gen
    bash docs/generate-md.sh

# Build the docs site into www/public/linecop
build: gen
    # `--clean`: tola does not track a `json()` or `read()` of a generated
    # file as a page dependency, so an incremental build keeps the HTML of a
    # page whose facts changed.
    cd www && tola build --clean
    python3 www/site-check.py --fix
    # Pagefind indexes the normalized pages and writes public/linecop/pagefind/,
    # which the masthead loads at runtime (see www/templates/layout.typ).
    pagefind --site www/public/linecop --silent

# Serve the docs locally with hot reload (no search index)
serve: gen
    cd www && tola serve

# Fail if generated Markdown has drifted from docs/src
md-check: gen _md-check

# Renders into a fresh temp directory and diffs each declared output against
# the committed file, so a stale or hand-edited copy fails by name. Rendering
# in place first would overwrite the evidence before it is read.
[private]
_md-check:
    #!/usr/bin/env bash
    set -euo pipefail
    out=$(mktemp -d)
    listed=$(mktemp)
    trap 'rm -rf "$out" "$listed"' EXIT
    bash docs/generate-md.sh "$out" >"$listed"
    status=0
    while IFS= read -r rel; do
        if ! diff -u "$rel" "$out/$rel"; then
            echo "docs::md-check: $rel is stale; run: just docs::md" >&2
            status=1
        fi
    done <"$listed"
    exit "$status"

# Lint the Typst prose with Vale
prose:
    #!/usr/bin/env bash
    set -euo pipefail
    targets=()
    for dir in docs/src www/content www/utils; do
        [ -d "$dir" ] && targets+=("$dir")
    done
    if [ -f www/templates/layout.typ ]; then
        targets+=("www/templates/layout.typ")
    fi
    vale --no-global --config=.config/vale.ini "${targets[@]}"

# The docs gate: build, index, validate, Markdown drift and prose
check: gen
    #!/usr/bin/env bash
    set -euo pipefail
    (cd www && tola build --clean)
    python3 www/site-check.py --fix
    pagefind --site www/public/linecop --silent
    (cd www && tola validate)
    just docs::_md-check
    just docs::prose
