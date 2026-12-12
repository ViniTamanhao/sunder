#!/usr/bin/env bash
# Normalize source paths embedded in panic locations and generated Cranelift code.
set -euo pipefail
cd "$(dirname "$0")/.."
registry=$(realpath "${CARGO_HOME:-$HOME/.cargo}/registry")
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$PWD=/sunder"$'\x1f'"--remap-path-prefix=$registry=/cargo/registry"
rustup run 1.100.1 cargo build --release --locked
