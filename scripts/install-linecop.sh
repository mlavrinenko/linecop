#!/usr/bin/env bash
# Install the linecop release binary for this runner.
set -euo pipefail

fail() {
    echo "::error title=linecop install::$*" >&2
    exit 1
}

case "$(uname -s)" in
    Linux) os=unknown-linux-gnu ;;
    Darwin) os=apple-darwin ;;
    MINGW* | MSYS* | CYGWIN*)
        fail "linecop runs on Linux and macOS runners only; use WSL or cargo install linecop on Windows"
        ;;
    *)
        fail "unsupported operating system: $(uname -s)"
        ;;
esac

case "$(uname -m)" in
    x86_64 | amd64) arch=x86_64 ;;
    arm64 | aarch64) arch=aarch64 ;;
    *) fail "unsupported architecture: $(uname -m)" ;;
esac
target="$arch-$os"

ref="${LINECOP_VERSION:-${LINECOP_ACTION_REF:-}}"
ref="$(printf '%s' "$ref" | sed 's/^[[:space:]]*//; s/[[:space:]]*$//')"
[ -n "$ref" ] || fail "no version: point the action at a release tag or set the version input"
version="${ref#v}"
case "$version" in
    [0-9]*.[0-9]*.[0-9]*) ;;
    *) fail "'$ref' is not a release tag; set the version input to one, e.g. version: v0.9.0" ;;
esac
tag="v$version"

repository="${LINECOP_REPOSITORY:-mlavrinenko/linecop}"
repository="$(printf '%s' "$repository" | sed 's/^[[:space:]]*//; s/[[:space:]]*$//')"

install_dir="${LINECOP_INSTALL_DIR:-${RUNNER_TEMP:-${TMPDIR:-/tmp}}/linecop/bin}"
mkdir -p "$install_dir"
download_dir="$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/linecop-download.XXXXXX")"
trap 'rm -rf "$download_dir"' EXIT

binary="linecop-$target"
url="https://github.com/$repository/releases/download/$tag"
curl -fsSL --retry 3 -o "$download_dir/$binary" "$url/$binary" \
    || fail "cannot download $url/$binary"
curl -fsSL --retry 3 -o "$download_dir/$binary.sha256" "$url/$binary.sha256" \
    || fail "cannot download $url/$binary.sha256; this release predates checksum assets"

(
    cd "$download_dir"
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum -c "$binary.sha256"
    else
        shasum -a 256 -c "$binary.sha256"
    fi
) || fail "checksum mismatch for $binary"

install -m 0755 "$download_dir/$binary" "$install_dir/linecop"
if [ -n "${GITHUB_PATH:-}" ]; then
    echo "$install_dir" >>"$GITHUB_PATH"
fi
echo "installed linecop $tag ($target) at $install_dir/linecop"
