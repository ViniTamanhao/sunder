#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
scripts/build-guests.sh
cargo_pinned() { rustup run 1.100.1 cargo "$@"; }
cargo_pinned fmt --all -- --check
cargo_pinned clippy --all-targets --locked -- -D warnings
cargo_pinned clippy --release --target wasm32-wasip2 -p sunder-plugin -p sunder-storage -p sunder-relay -p sunder-storage-alt -p sunder-sensor -p sunder-preview -p sunder-recorder --locked -- -D warnings
# Every adversarial guest runs under a child timeout in tests/adversarial.rs.
command -v timeout >/dev/null
command -v prlimit >/dev/null
cargo_pinned test --locked
cargo_pinned build --release --locked
release_dir=${CARGO_TARGET_DIR:-target}/release
scripts/review-example.sh "$(realpath "$release_dir/sunder")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
scripts/stage.sh "$tmp/moisture"
smoke=$PWD/scripts/smoke.sh
host=$(realpath "$release_dir/sunder")
(cd "$tmp/moisture" && timeout 30 "$smoke" "$host")
cargo_pinned run --locked --example controller -- 2000
python3 scripts/docs.py
