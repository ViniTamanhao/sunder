#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
scripts/build-guests.sh
cargo_pinned() { rustup run 1.100.1 cargo "$@"; }
cargo_pinned fmt --all -- --check
cargo_pinned clippy --all-targets --locked -- -D warnings
cargo_pinned clippy --release --target wasm32-wasip2 -p sunder-plugin -p sunder-storage -p sunder-relay -p sunder-storage-alt --locked -- -D warnings
cargo_pinned test --locked
cargo_pinned build --release --locked
release_dir=${CARGO_TARGET_DIR:-target}/release
scripts/review-example.sh "$(realpath "$release_dir/sunder")"
