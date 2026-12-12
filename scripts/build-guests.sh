#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
rustup run 1.100.1 cargo build --locked --release --target wasm32-wasip2 --target-dir target -p sunder-plugin -p sunder-storage -p sunder-relay -p sunder-storage-alt -p sunder-sensor -p sunder-preview -p sunder-recorder
