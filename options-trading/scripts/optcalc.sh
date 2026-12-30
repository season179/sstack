#!/bin/sh
# Runs the Rust calculator in scripts/optcalc, building it when the source has changed.
# Build files stay out of the skill folder. Run with --help for usage, or self-test to run its tests.
set -eu
crate="$(cd "$(dirname "$0")" && pwd)/optcalc"
command -v cargo >/dev/null 2>&1 || { echo "BAD INPUT: needs Rust 1.88 or newer, with cargo on PATH (brew install rust)" >&2; exit 2; }
export CARGO_TARGET_DIR="${OPTCALC_TARGET_DIR:-$HOME/.cache/optcalc}"
if [ "${1:-}" = self-test ]; then
  exec cargo test --quiet --locked --manifest-path "$crate/Cargo.toml"
fi
cargo build --quiet --release --locked --manifest-path "$crate/Cargo.toml" >&2
exec "$CARGO_TARGET_DIR/release/optcalc" "$@"
