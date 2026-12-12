# SUNDER

**Explicit authority. Inspectable composition. Enforceable execution.**

SUNDER is an experimental Linux CLI and Rust library for reviewing and running WebAssembly components. It shows how a dependency change can affect access to a host resource, then verifies the approved binaries, connections, grants and resource limits before any guest starts.

## Why review the connections?

A vendor supplies a soil-moisture sensor extension. You want its calibration algorithm to run without direct access to your controller’s state. Today the extension submits readings to a preview service. Tomorrow an updated service can write them into the controller’s map.

The extension’s own permissions stayed empty. Even inside an isolated process, the choice of service changes what the extension can influence.

```text
sensor  ── record-sample(percent) ──▶  sink  ── protected-kv ──▶  host map
no direct grant                       recorder only             per invocation
```

SUNDER traces that route. At runtime the host checks the actual writer’s grant. A route describes possible influence and never authorizes an operation.

## Quickstart

The **0.5.0 alpha candidate** is available for local evaluation. There is no published binary. From an [extracted evaluation bundle](INSTALL.md), try the recorder with no Rust toolchain installed.

```sh
./sunder run moisture/update.toml --locked --lockfile moisture/update.lock --sample 2000
```

```text
Verified sha256:619c8600de4baa2d690346e60b79af034c01e505b5c04297a1c9a75711829045
Call: sensor -> sink.record-sample
Protected write by sink: authorized
Guest result: 50
Protected map: {1: 50}
```

The example maps a 12-bit reading of 2000 to 50% moisture. The recorder chooses slot 1. Each run starts with an empty map.

**From source** on x86-64 Linux with rustup, a native linker and initial registry access, run these commands from the checkout.

```sh
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-wasip2
scripts/build-guests.sh
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"
cd examples/moisture
sunder run update.toml --locked --lockfile update.lock --sample 2000
```

If local bytes differ, preserve the supplied lock and [review the build](docs/tutorials/review.md). Use only trusted inputs here. For untrusted artifacts, [contain preparation too](docs/guides/deployment.md).

## Review a dependency update

Continue in the moisture directory with `sunder` on PATH. Inspect the new route and compare the two recorded compositions offline.

```sh
sunder explain update.toml sensor protected-kv
sunder diff sunder.lock update.lock
```

The diff includes a replacement artifact digest for `sink` and these changes.

```text
Resource invocation max_host_calls: 1 => 2 (relaxed)
Potential indirect sensor / protected-kv: unreachable => sensor -> sink -> protected-kv
Direct grant added sink -> protected-kv
```

One service call plus one write now requires two mediated attempts. Decide whether to allow the sink to write **any** numeric key, even though this implementation uses only key 1. Selecting the preview lock for this update fails verification. [Try both decisions](docs/tutorials/review.md).

## How it works

```text
TOML + local components → validate and prepare → inspect authority
                                   │
                                   └─ generate JSON contract → review and retain
                                                                     │
current components + manifest → check against trusted contract ◀────┘
                                   │
                                   └─ execute retained components in separate stores
```

Wasmtime checks typed interfaces. SUNDER hashes the exact bytes it compiles and binds the effective resource policy to the contract. Initialization and delegated calls spend the same invocation budget. Changing the input changes the work, while the reviewed composition stays fixed.

## Documentation

- [Build your first independent component](docs/tutorials/component.md)
- [Embed verified execution in Rust](docs/guides/embedding.md)
- [Review changes in CI](docs/guides/deployment.md) and [read the CLI reference](docs/cli.md)
- [Documentation index](docs/README.md) · [Security model](docs/security-model.md) · [Evaluation](docs/feasibility.md)

## Status and security

The alpha supports one synchronous scalar service per consumer and one protected, invocation-local map. It exposes no general WASI services. Reachability is conservative. A digest cannot establish authorship or safe behavior. Guest quotas leave compiler work and process memory outside their boundary. Avoid production or multi-tenant use. [Security reporting](SECURITY.md)

## Development and license

Run `scripts/check.sh` for local verification and `scripts/release.sh` to prepare a Linux archive. See [contributing](CONTRIBUTING.md) and [changes](CHANGELOG.md).

SUNDER is released under the [MIT License](LICENSE). Third-party dependencies retain their own licenses.
