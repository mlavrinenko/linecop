#!/usr/bin/env bash
# www/generate-facts.sh — derive the drift-prone doc facts from their sources.
#
# The pages restate facts that already have a machine-readable source: the
# crate metadata, the action's inputs and outputs, the release targets and the
# route map. This script reads each source once, writes www/generated/facts.json
# (gitignored, a build artifact beside generate.sh's captures), and lets a page
# state the fact by reading the file, never by repeating it by hand.
#
# www/generate.sh calls this at the end of its own run. `just docs::gen` runs
# only generate.sh, so this script is not a separate entry point for a recipe.
#
# The dev shell's `yq` is python-yq 3.4.3, which transcodes YAML to JSON by
# default; a Go-yq `-o=json` flag does not exist there. `jq` does the assembly.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$SCRIPT_DIR/.." && pwd)"
OUT="$SCRIPT_DIR/generated"
mkdir -p "$OUT"

cd "$REPO"

# One package, so `packages[0]` is linecop itself; `--no-deps` keeps the list
# free of the dependency graph.
meta="$(cargo metadata --no-deps --format-version 1)"
action="$(yq '.' action.yml)"
release="$(yq '.jobs.build.strategy.matrix.include' .github/workflows/release.yml)"
routes="$(jq '.' www/routes.json)"

jq -n \
  --argjson meta "$meta" \
  --argjson action "$action" \
  --argjson release "$release" \
  --argjson routes "$routes" \
  '{
    name: $meta.packages[0].name,
    version: $meta.packages[0].version,
    description: $meta.packages[0].description,
    repository: $meta.packages[0].repository,
    license: $meta.packages[0].license,
    msrv: $meta.packages[0].rust_version,
    keywords: $meta.packages[0].keywords,
    action: {
      inputs: $action.inputs,
      outputs: $action.outputs,
    },
    release: {
      targets: $release,
    },
    routes: $routes,
  }' >"$OUT/facts.json"
