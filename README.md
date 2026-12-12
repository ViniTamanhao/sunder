# SUNDER

> Explicit authority. Inspectable composition. Enforceable execution.

SUNDER 0.4.0 is an experimental Linux CLI for reviewing and running third-party WebAssembly components. An extension denied a direct write may still ask its dependency to write. SUNDER shows the bindings and grants behind that relationship, records the exact component binaries, and checks the reviewed composition before the first guest initializes. Each invocation enforces the reviewed resource policy.

```text
manifest + local artifacts → validated composition → candidate JSON contract
                                    ↓                         ↓ review
                              authority graph           trusted contract
                                    ↓                         ↓ verify
                             inspect / explain        prepared composition → run

previous contract + candidate contract → offline diff of bytes, bindings and authority
```

Each manifest instance is a separate principal. This minimal inspection-only manifest works in a directory containing storage.wasm.

```toml
schema-version = 1
name = "single"

[components.recorder]
artifact = "storage.wasm"
capabilities = ["protected-kv"]
```

The executable multi-hop example binds plugin to relay and relay to storage. Only storage receives the write grant. Its interface lets the caller supply a sample. Storage chooses what to write. [Example manifest](examples/multi-hop/sunder.toml)

## Build, review and execute

Use Linux with rustup, a native linker, and a populated Cargo registry or initial network access. From the repository root:

```sh
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-wasip2
scripts/check.sh
export PATH="$PWD/target/release:$PATH"
manifest=examples/multi-hop/sunder.toml
sunder validate "$manifest"
sunder inspect "$manifest"
sunder explain "$manifest" plugin protected-kv
sunder lock "$manifest"
sunder inspect-lock examples/multi-hop/sunder.lock
sunder verify "$manifest"
sunder run "$manifest" --locked
```

Review the generated record and preserve it in a trusted location. An independently supplied --expect-contract digest can pin the review decision. A lock by itself cannot authenticate who selected it. Unlocked run remains available for development and accepts the current artifact contents.

Observed locked execution:

```text
Verified sha256:22788be3e2ed7f280d209eff4056fe49f8bfe1ce69dba92ad75ce67139fd6957
Call: plugin -> relay.record-sample
Call: relay -> storage.record-sample
Protected write by plugin: denied
Protected write by storage: authorized
Guest result: 100042
Protected map: {7: 100042}
```

## Review a dependency update

After changing an artifact or a declaration, preserve the old lock and write a separate candidate.

```sh
sunder lock "$manifest" --output candidate.lock
sunder diff examples/multi-hop/sunder.lock candidate.lock
sunder diff examples/multi-hop/sunder.lock candidate.lock --format json
```

After review, select the candidate explicitly with `sunder run "$manifest" --locked --lockfile candidate.lock`. Adopt the exact reviewed file through version control. A failed verification calls for investigating the discrepancy.

Run `scripts/review-example.sh` to substitute a genuine WIT-compatible provider in a temporary project. The original contract rejects it. The diff identifies a changed storage digest with the same authority, and the selected candidate writes key 8 instead of key 7. [Historical experiments](docs/experiments.md) · [Current lockfile](docs/examples/multi-hop-v2.lock)

## Review resource boundaries

Finite defaults apply even to unlocked runs. For example, append this table to the multi-hop manifest before generating a separate candidate.

```toml
[resources]
fuel = 2000000
max_component_calls = 1
```

The diff starts with these resource changes.

```text
Resource invocation fuel: 1000000 => 2000000 (relaxed)
Resource invocation max_component_calls: 1000 => 1 (tightened)
```

It also identifies the changed fuel share of each store. This candidate stops at the relay because the second call exceeds the limit. Use `sunder run "$manifest" --locked --lockfile candidate.lock --format json` for status, phase, effective policy, reservations and operation counts. The [original report](docs/examples/locked-report.json) and [terminated report](docs/examples/call-limit-report.json) show the difference. The original run consumed 255 reported fuel units across three stores, with one denial, one authorized write and two mediated calls. Format 1 locks remain available for [offline comparison and migration](docs/execution-contracts.md).

Fuel, linear bytes and table slots are partitioned once. Initialization and repeated calls spend the same allocations. A shared guest deadline, bounded call depth, object counts, host attempts, event details and key count complement these limits. Inputs must be bounded local regular files. See [policy and ceilings](docs/resource-policy.md) and [accounting](docs/resource-accounting.md).

After building guests, run `cargo test --locked --test adversarial` with GNU timeout installed. [Adversarial evidence](docs/adversarial-tests.md) covers loops, growth, denied floods and nested failures. Run `scripts/benchmark.sh` with Python 3 for [release measurements](docs/benchmarks.md). This experimental runtime provides no production availability guarantee. Use separate OS containment for hostile compilation and process isolation.

## Scope

The bounded runtime supplies one synchronous scalar service and one protected in-memory map. Reachability describes potential influence. A granted guest may misuse its permission. Host integrity, native compilation costs, process CPU and RSS, reproducible compiler output and provenance remain outside the demonstrated guarantees.

v0.1 established typed execution, v0.2 introduced authority analysis, v0.3 added contracts and v0.3.1 addressed independent review findings. v0.4 enforces resource-aware contracts and v0.5 targets public alpha delivery. [Roadmap](docs/roadmap.md) · [Feasibility](docs/feasibility.md) · [v0.3.0 Review](docs/reviews/v0.3.0-independent-review.md) · [Prior art](docs/prior-art.md)

[Execution contracts](docs/execution-contracts.md) · [Security diffs](docs/security-diffs.md) · [CLI](docs/cli.md) · [Development](docs/development.md) · [Manifest](docs/manifest.md) · [Authority graph](docs/authority-graph.md) · [Architecture](docs/architecture.md) · [Security model](docs/security-model.md) · [Vision](docs/vision.md)
