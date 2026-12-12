#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir "$1"
for name in sunder update; do
    sed 's|../../target/wasm32-wasip2/release/||g' "examples/moisture/$name.toml" >"$1/$name.toml"
    cp "examples/moisture/$name.lock" "$1/"
done
for guest in sensor preview recorder; do
    cp "target/wasm32-wasip2/release/sunder_$guest.wasm" "$1/"
done
