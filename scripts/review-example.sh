#!/bin/sh
# Review a compatible local substitution with the release binary and real guests.
set -eu
cd "$(dirname "$0")/.."
host=${1:-"$PWD/target/release/sunder"}
demo=$(mktemp -d)
trap 'rm -rf "$demo"' EXIT
sed 's|../../target/wasm32-wasip2/release/||g' examples/multi-hop/sunder.toml > "$demo/sunder.toml"
for role in plugin relay storage; do
    cp "target/wasm32-wasip2/release/sunder_${role}.wasm" "$demo/"
done
cp target/wasm32-wasip2/release/sunder_storage_alt.wasm "$demo/alternative.wasm"
cd "$demo"
"$host" lock sunder.toml
"$host" verify sunder.toml
"$host" run sunder.toml --locked
cp alternative.wasm sunder_storage.wasm
"$host" validate sunder.toml
if "$host" run sunder.toml --locked; then exit 1; fi
"$host" lock sunder.toml --output candidate.lock
"$host" diff sunder.lock candidate.lock
"$host" run sunder.toml --locked --lockfile candidate.lock
