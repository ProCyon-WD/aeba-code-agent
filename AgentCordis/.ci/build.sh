#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."

# Preserve the regression exit code when the Jenkins SDK archives diagnostics.
archive_logs() {
    local status=$?
    if command -v saveLogs >/dev/null 2>&1; then
        saveLogs tmp/cordis-ci || true
    fi
    exit "$status"
}
trap archive_logs EXIT

rustup update stable --no-self-update
rustup component add clippy rustfmt
python3 -B scripts/run_cordis_ci.py --suite all
