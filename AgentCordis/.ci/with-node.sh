#!/usr/bin/env bash
set -euo pipefail

# Both Jenkins builders are Linux x86_64. Version and official SHASUMS256
# entry are updated together when upgrading the Cordis compatibility suite.
version=24.23.0
sha256=2fc22187ff0f84142061112bb34fa8e1f5161172f0735b8aa98ba45917fa2369
if [[ "$(uname -s)/$(uname -m)" != Linux/x86_64 ]]; then
    echo "Cordis Jenkins Node runtime requires Linux x86_64." >&2
    exit 1
fi

archive="node-v${version}-linux-x64.tar.xz"
root="$(cd "$(dirname "$0")/.." && pwd)"
cache="$root/target/cordis-ci-tools"
mkdir -p "$cache"
runtime=$(mktemp -d)
trap 'rm -rf -- "$runtime"' EXIT

verify() {
    printf '%s  %s\n' "$sha256" "$1" | sha256sum --check --status
}

# Publish only a complete, verified archive. Keep an extracted toolchain private
# to this invocation; concurrent jobs share neither writable binaries nor npm.
(
    flock -x 9
    if [[ -f "$cache/$archive" ]] && verify "$cache/$archive"; then
        echo "[cordis-ci] Node.js $version cache hit"
    else
        echo "[cordis-ci] Downloading Node.js $version"
        partial=$(mktemp "$cache/.download.XXXXXXXX")
        trap 'rm -f -- "$partial"' EXIT
        curl --fail --show-error --silent --location --proto '=https' --proto-redir '=https' \
            --retry 2 --connect-timeout 15 --speed-limit 1024 --speed-time 60 --max-time 600 \
            "https://nodejs.org/dist/v$version/$archive" --output "$partial"
        if ! verify "$partial"; then
            echo "[cordis-ci] Node.js $version archive checksum mismatch" >&2
            exit 1
        fi
        mv -fT -- "$partial" "$cache/$archive"
    fi
) 9>"$cache/$archive.lock"

tar -xJf "$cache/$archive" -C "$runtime" --strip-components=1
export PATH="$runtime/bin:$PATH"
"$@"
