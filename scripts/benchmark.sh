#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
# Pin both the Cargo driver and the compiler used by its child processes.
unset RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_RUSTC_WRAPPER CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_TARGET CARGO_TARGET_DIR CARGO_BUILD_TARGET_DIR
export RUSTUP_TOOLCHAIN=1.100.1
RUSTC=$(rustup which --toolchain "$RUSTUP_TOOLCHAIN" rustc)
export RUSTC
scripts/build-guests.sh
rustup run "$RUSTUP_TOOLCHAIN" cargo build --release --locked
git rev-parse HEAD
uname -sr
"$RUSTC" -Vv
grep -m1 'model name' /proc/cpuinfo
timeout 600 rustup run "$RUSTUP_TOOLCHAIN" cargo bench --locked --bench measure
python3 - "$@" <<'PY'
import subprocess, sys, time, tempfile
from pathlib import Path
manifest = "examples/multi-hop/sunder.toml"
for binary in ["target/release/sunder", *sys.argv[1:]]:
    with tempfile.TemporaryDirectory() as directory:
        lock = str(Path(directory)/"bench.lock")
        def run(*args):
            subprocess.run([binary,*args],stderr=subprocess.PIPE,stdout=subprocess.PIPE,check=True,timeout=10)
        run("lock",manifest,"--output",lock)
        for command,options in [("validate",[]),("verify",["--lockfile",lock]),
                                ("run",["--locked","--lockfile",lock])]:
            samples = []
            for i in range(35):
                start = time.perf_counter_ns()
                run(command,manifest,*options)
                if i >= 4:
                    samples.append((time.perf_counter_ns()-start)/1000)
            samples.sort()
            print(binary,command,"median/p95 us",samples[15],samples[29])
PY
