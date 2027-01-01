#!/usr/bin/env sh
# Thin decoupled wrapper delegating theme checks and fleet audits to idle-theme-check / xtask.
set -eu

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

if [ "$#" -gt 0 ] && { [ "$1" = "audit-consumers" ] || [ "$1" = "consumer-check" ]; }; then
    exec cargo run --quiet --manifest-path "$REPO_ROOT/Cargo.toml" --package xtask -- "$@"
fi

if [ "$#" -gt 0 ] && { [ "$1" = "check" ] || [ "$1" = "lint" ]; }; then
    shift
fi

if [ -n "${IDLE_THEME_CHECK_BIN:-}" ]; then
    exec "$IDLE_THEME_CHECK_BIN" check "$@"
fi

if command -v idle-theme-check >/dev/null 2>&1; then
    exec idle-theme-check check "$@"
fi

if [ -f "$REPO_ROOT/crates/idle-theme-check/Cargo.toml" ]; then
    exec cargo run --quiet --manifest-path "$REPO_ROOT/Cargo.toml" --package idle-theme-check -- check "$@"
fi

exec cargo xtask check-theme "$@"
