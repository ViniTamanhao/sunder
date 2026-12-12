# Run untrusted components in a Linux worker

Use a disposable unprivileged account with no secrets. Separately isolate guest **builds** in a clean job or VM. Cargo build scripts can execute native code. Never take the host, wrapper, approval or job definition from the candidate. Accept a small, size-limited staging directory with ordinary local files, no symlinks, submounts or devices. Freeze it before review. Keep approvals outside candidate control.

[worker.sh](../../scripts/worker.sh) requires Bash, GNU timeout, util-linux prlimit, ldd and rootless Bubblewrap with user namespaces enabled. It binds a trusted dynamically linked host and its libraries, read-only staged input and one disposable writable directory. Use a quota-limited scratch filesystem. The wrapper clears the environment, denies capabilities, uses private namespaces including network and PID, disconnects stdin and caps stdout and stderr separately at 1 MiB through regular files. It limits address space to 1 GiB, CPU time per process to 8 seconds and elapsed time to 15 seconds with a 2-second kill grace period. It disables core dumps. Namespace teardown and parent death terminate workers. Traps remove captured logs. Clean up the output directory after review.

Run from a trusted checkout after a release build. This example stages known guests. For a bundle, set `SUNDER_BIN` to the absolute path of its trusted executable and use its flat moisture directory.

```sh
job=$(mktemp -d)
scripts/stage.sh "$job/input"
mkdir "$job/out"
scripts/worker.sh "$job/input" "$job/out" run update.toml --locked --lockfile update.lock --sample 2000
```

The lock in this demonstration comes from the trusted example. For external jobs, inject the approval separately as below. Apply the worker to validate, inspect, explain, lock, inspect-lock, diff and verify as well. For lock generation use `--output /out/candidate.lock`. Use an empty output directory each time. Input is readable by the host, so stage no secrets. Treat diagnostics as untrusted, including terminal escapes and CI control sequences. The writable output mount and host kernel remain attack surfaces. Per-file limits cannot cap total disk use or every native resource. Do not disable OS protections if namespace creation fails. Use a disposable VM instead.

### Review gate for another project

Use these steps with a trusted pipeline on a Linux runner supporting the worker. In the isolated build job, build the candidate and export only the flat manifest and two guest binaries. For this repository the equivalent steps are `scripts/build-guests.sh` and `scripts/stage.sh "$job/input"`. The gate copies only `update.toml`, `sunder_sensor.wasm` and `sunder_recorder.wasm`. Supply the previous contract from a protected revision. Run the [review script](../../scripts/review-ci.sh) in the trusted review job.

```sh
scripts/review-ci.sh "$job/input" examples/moisture/sunder.lock
```

Expect status 2. The worker creates a separate candidate and compares it with the approval offline. Retain the review output in a restricted log. Status 1 indicates SUNDER failure. Treat any other nonzero status, including supervisor termination, as a failed job. Status 0 means equivalent records. **No execution occurs by default.** Check every change, including artifact-only updates and reductions. Preserve the exact candidate through an independent review step, using the worker lock command above, then promote the reviewed record through protected version control.

For the known example the separately supplied `update.lock` is that second approval. Execute only in a manually selected job with the reviewed record.

```sh
scripts/review-ci.sh "$job/input" examples/moisture/update.lock --execute
```

This requires an equal diff and repeats verification inside the execution worker. Discard the job workspace afterward. The Linux example was tested on Fedora with Bubblewrap 0.13.1. Other runners may restrict unprivileged namespaces. [Bubblewrap options](https://manpages.debian.org/testing/bubblewrap/bwrap.1.en.html)
