#!/bin/sh
# Run in a staged moisture directory with a trusted binary.
set -eu
host=$1
test "$("$host" --version)" = "sunder 0.5.0"
"$host" --help
"$host" validate sunder.toml
"$host" inspect sunder.toml
"$host" explain update.toml sensor protected-kv
"$host" verify sunder.toml
"$host" run sunder.toml --locked --sample 2000 >preview.txt
grep -Fx 'Guest result: 50' preview.txt
grep -Fx 'Protected map: {}' preview.txt
"$host" lock update.toml --output candidate.lock
"$host" diff update.lock candidate.lock --check
status=0
"$host" diff sunder.lock candidate.lock --check >review.txt || status=$?
test "$status" = 2
grep -F 'sensor -> sink -> protected-kv' review.txt
grep -F 'Artifact sink:' review.txt
grep -F 'max_host_calls: 1 => 2' review.txt
if "$host" run update.toml --locked --sample 2000 >failed.txt 2>rejection.txt; then exit 1; fi
test ! -s failed.txt
grep -F 'contract mismatch' rejection.txt
"$host" run update.toml --locked --lockfile update.lock --sample 2000 >result.txt
grep -Fx 'Protected write by sink: authorized' result.txt
grep -Fx 'Protected map: {1: 50}' result.txt
