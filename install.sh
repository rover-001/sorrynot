#!/bin/sh
set -eu

# Installer script for sorrynot CLI.
# Usage:
#   ./install.sh                Check prerequisites and print install instructions
#   ./install.sh --from-source  Build and install sorrynot from this repository

FROM_SOURCE=0

for arg in "$@"; do
    case "$arg" in
        --from-source)
            FROM_SOURCE=1
            ;;
        -h|--help)
            cat <<'EOF'
Usage: ./install.sh [--from-source]

Options:
  --from-source   Build and install the sorrynot CLI from local source via cargo
  -h, --help      Show this help message
EOF
            exit 0
            ;;
        *)
            printf 'error: unknown option: %s\n' "$arg" >&2
            exit 2
            ;;
    esac
done

missing=0

check_cmd() {
    cmd="$1"
    hint="$2"
    if command -v "$cmd" >/dev/null 2>&1; then
        printf '[ok] %s: %s\n' "$cmd" "$("$cmd" --version 2>/dev/null | head -n 1 || printf 'found')"
    else
        printf '[missing] %s (%s)\n' "$cmd" "$hint" >&2
        missing=1
    fi
}

printf 'Checking sorrynot prerequisites...\n'
check_cmd rustc "install via https://rustup.rs"
check_cmd cargo "install via https://rustup.rs"
check_cmd elan "install via https://github.com/leanprover/elan"

if [ "$missing" -ne 0 ]; then
    printf '\nOne or more required tools are missing. Install them and re-run ./install.sh.\n' >&2
    exit 1
fi

if [ "$FROM_SOURCE" -eq 1 ]; then
    SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
    if [ ! -f "$SCRIPT_DIR/Cargo.toml" ]; then
        printf 'error: Cargo.toml not found in %s\n' "$SCRIPT_DIR" >&2
        exit 1
    fi
    printf '\nBuilding and installing sorrynot from %s...\n' "$SCRIPT_DIR"
    cargo install --path "$SCRIPT_DIR/crates/sorrynot-cli" --locked
    printf '\nInstalled successfully. Run: sorrynot --help\n'
else
    printf '\nAll prerequisites found.\n'
    printf 'To build and install from source, run:\n'
    printf '  ./install.sh --from-source\n'
fi
