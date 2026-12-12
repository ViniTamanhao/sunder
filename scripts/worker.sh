#!/usr/bin/env bash
# Trusted launcher. Stage ordinary files only. OUT is disposable and initially empty.
set -euo pipefail
[[ $EUID != 0 && $# -ge 3 ]] || { echo "Use as non-root: worker.sh INPUT OUT COMMAND ..." >&2; exit 1; }
input=$(realpath -e "$1")
out=$(realpath -e "$2")
shift 2
[[ -d $input && -d $out && -z $(ls -A "$out") ]] || exit 1
host=$(realpath -e "${SUNDER_BIN:-target/release/sunder}")
# Bind only the native dependencies of the trusted host.
maps=()
for lib in $(ldd "$host" | awk '$2=="=>" && $3~/^\// {print $3} $1~/^\// {print $1}'); do
    maps+=(--ro-bind "$lib" "$lib")
done
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
status=0
timeout -k 2 15 prlimit --as=1073741824 --cpu=8 --core=0 --fsize=1048576 -- \
    bwrap --unshare-all --unshare-user --unshare-net --disable-userns \
    --die-with-parent --new-session --cap-drop ALL --clearenv \
    "${maps[@]}" --ro-bind "$host" /sunder --ro-bind "$input" /input \
    --bind "$out" /out --chdir /input -- /sunder "$@" \
    </dev/null >"$tmp/stdout" 2>"$tmp/stderr" || status=$?
cat "$tmp/stdout"
cat "$tmp/stderr" >&2
exit "$status"
