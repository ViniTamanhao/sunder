#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
scripts/build-guests.sh
cargo build --release --locked
git rev-parse HEAD
uname -sr
rustc -V
grep -m1 'model name' /proc/cpuinfo
timeout 600 cargo bench --locked --bench measure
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
