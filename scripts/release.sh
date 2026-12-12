#!/usr/bin/env bash
# Prepare local artifacts only. No upload or publication credentials.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $(uname -sm) == "Linux x86_64" ]]
unset CARGO_TARGET_DIR CARGO_BUILD_TARGET_DIR CARGO_BUILD_TARGET
scripts/check.sh
name=sunder-0.5.0-linux-x86_64
dist=$PWD/target/dist
mkdir -p "$dist"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
root=$tmp/$name
mkdir "$root"
cp target/release/sunder RELEASE_NOTES.md CHANGELOG.md INSTALL.md SECURITY.md "$root/"
cp LICENSE THIRD_PARTY.md "$root/"
python3 scripts/notices.py "$root/notices"
scripts/stage.sh "$root/moisture"
cp scripts/worker.sh "$root/"
sed -e 's|../../INSTALL.md|INSTALL.md|' -e 's|../manifest.md|wit/demo.wit|' \
    docs/tutorials/component.md >"$root/COMPONENT.md"
mkdir -p "$root/wit" "$root/sensor/src"
cp wit/demo.wit "$root/wit/"
cp components/sensor/Cargo.toml "$root/sensor/"
cp components/sensor/src/lib.rs "$root/sensor/src/"
sed -i 's|../../wit|../wit|' "$root/sensor/src/lib.rs"
cp rust-toolchain.toml "$root/"
cp Cargo.lock "$root/sensor/"
# Resolve just the standalone starter from already fetched locked versions.
(cd "$root/sensor" && cargo metadata --format-version 1 --filter-platform wasm32-wasip2 --offline >/dev/null)
git rev-parse HEAD >"$root/REVISION"
tar --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner --mode='u+rwX,go+rX,go-w' \
    -C "$tmp" -cf - "$name" | gzip -n >"$tmp/$name.tar.gz"
mkdir "$tmp/install"
tar xzf "$tmp/$name.tar.gz" -C "$tmp/install"
installed=$tmp/install/$name
python3 scripts/docs.py "$installed"
cmp LICENSE "$installed/LICENSE"
cmp THIRD_PARTY.md "$installed/THIRD_PARTY.md"
diff -r "$root/notices" "$installed/notices"
test -s "$installed/notices/INDEX.txt"
smoke=$PWD/scripts/smoke.sh
(cd "$installed/moisture" && env -i PATH=/usr/bin:/bin timeout 30 "$smoke" "$installed/sunder")
(cd "$installed/sensor" && cargo build --release --locked --offline --target wasm32-wasip2)
cp "$installed/sensor/target/wasm32-wasip2/release/sunder_sensor.wasm" "$installed/moisture/"
(cd "$installed/moisture" && "$installed/sunder" lock update.toml --output rebuilt.lock &&
    "$installed/sunder" run update.toml --locked --lockfile rebuilt.lock --sample 2000 >rebuilt.txt &&
    grep -Fx 'Protected map: {1: 50}' rebuilt.txt)
mv "$tmp/$name.tar.gz" "$dist/"
cd "$dist"
sha256sum "$name.tar.gz" >"$name.tar.gz.sha256"
sha256sum -c "$name.tar.gz.sha256"
