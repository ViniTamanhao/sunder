# SUNDER

> Explicit authority. Inspectable composition. Enforceable execution.

SUNDER 0.3.1 is an experimental Linux CLI for reviewing and running third-party WebAssembly components. An extension denied a direct write may still ask its dependency to write. SUNDER shows the bindings and grants behind that relationship, records the exact component binaries, and checks the reviewed composition before the first guest initializes.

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
Verified sha256:a3496df1f49b7f4763f35d3d46b36c92d6f86061047f8c93c18e617b8c9be309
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

Run `scripts/review-example.sh` to substitute a genuine WIT-compatible provider in a temporary project. The original contract rejects it. The diff identifies a changed storage digest with the same authority, and the selected candidate writes key 8 instead of key 7. [Full output](docs/experiments.md) · [Actual lockfile](docs/examples/multi-hop.lock)

## Scope

The bounded runtime supplies one synchronous scalar service and one protected in-memory map. Reachability describes potential influence. A granted guest may misuse its permission. Host integrity, resource exhaustion, reproducible compiler output and provenance remain outside the demonstrated guarantees.

v0.1 established typed execution, v0.2 introduced authority analysis, v0.3 adds contracts and v0.3.1 addresses independent review findings. v0.4 addresses hardening and v0.5 targets public alpha delivery. [Roadmap](docs/roadmap.md) · [Feasibility](docs/feasibility.md) · [v0.3.0 Review](docs/reviews/v0.3.0-independent-review.md) · [Prior art](docs/prior-art.md)

[Execution contracts](docs/execution-contracts.md) · [Security diffs](docs/security-diffs.md) · [CLI](docs/cli.md) · [Development](docs/development.md) · [Manifest](docs/manifest.md) · [Authority graph](docs/authority-graph.md) · [Architecture](docs/architecture.md) · [Security model](docs/security-model.md) · [Vision](docs/vision.md)
