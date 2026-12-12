#!/usr/bin/env bash
# Run trusted tooling in a disposable Linux job. Input is staged by the operator.
set -euo pipefail
[[ $# == 2 || $# == 3 && $3 == --execute ]] || { echo 'Usage: review-ci.sh PROJECT APPROVED_LOCK [--execute]' >&2; exit 1; }
worker=$(dirname "$0")/worker.sh
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp"/{project,review,empty}
# PROJECT contains only regular files from an isolated build, with flat locators.
stage_file() {
    local source=$1 destination=$2 limit=$3
    [[ -f $source && ! -L $source ]] || return 1
    head -c "$((limit + 1))" -- "$source" >"$destination"
    if (( $(stat -c %s "$destination") > limit )); then
        echo "Review input exceeds $limit bytes" >&2
        return 1
    fi
}
stage_file "$1/update.toml" "$tmp/project/update.toml" 65536
for file in sunder_sensor.wasm sunder_recorder.wasm; do
    stage_file "$1/$file" "$tmp/project/$file" 4194304
done
stage_file "$2" "$tmp/project/approved.lock" 262144
"$worker" "$tmp/project" "$tmp/review" lock update.toml --output /out/candidate.lock
# Keep the trusted approval outside the writable output directory.
stage_file "$tmp/review/candidate.lock" "$tmp/project/candidate.lock" 262144
"$worker" "$tmp/project" "$tmp/empty" diff approved.lock candidate.lock --check
if [[ ${3:-} == --execute ]]; then
    "$worker" "$tmp/project" "$tmp/empty" run update.toml --locked --lockfile approved.lock --sample 2000
fi
