# SUNDER

**Make software authority reviewable.**

SUNDER is a security-first toolkit for composing, inspecting and executing WebAssembly components. It shows what each component can do directly, what it could influence through dependencies, and how those relationships change in an update. Before locked execution, SUNDER verifies the approved composition identity and execution policy.

*Explicit authority. Inspectable composition. Enforceable execution.*

## What changed if the sensor still returns 50%?

A greenhouse controller uses a vendor’s sensor extension to convert a raw reading into soil moisture. The extension sends the percentage to a preview service. An update replaces that service with a recorder that writes to a protected host map.

```text
sensor ── record-sample(50) ──▶ sink
                                 ├─ preview  → returns 50
                                 └─ recorder → returns 50 and writes slot 1
```

Both versions run inside the same application boundary. The sensor still has **no direct write grant**. Yet the new dependency lets it influence a write. Reviewing only the sensor’s permission list would miss that change.

SUNDER uses the same composition to explain this path, compare a proposed update and enforce the selection at runtime. Its host checks the actual writer’s grant on each operation.

## Quickstart

Build the experimental **0.5.0 alpha** from source on x86-64 GNU/Linux. You’ll need Git, rustup, a native C linker and initial network access. The checkout pins Rust 1.100.1 and the Wasm target. If you already have a matching archive, follow [installation](INSTALL.md) to skip compilation.

```sh
git clone https://github.com/ViniTamanhao/sunder.git
cd sunder
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-wasip2
scripts/build-guests.sh
scripts/native-release.sh
export PATH="$PWD/target/release:$PATH"
cd examples/moisture
sunder run sunder.toml --locked --sample 2000
```

The preview returns `Guest result: 50` and `Protected map: {}`. The sample is a 12-bit sensor reading. The supplied lock approves the example binaries and policy. If verification fails, keep the lock and [investigate the difference](docs/tutorials/review.md).

## Review the recorder update

Stay in the moisture directory. Trace the proposed route to the map, then compare the two contracts offline.

```sh
sunder explain update.toml sensor protected-kv
sunder diff sunder.lock update.lock
```

The diff identifies the replacement `sink` by its old and new SHA-256 digests. It also reports these changes.

```text
Resource invocation max_host_calls: 1 => 2 (relaxed)
Potential indirect sensor / protected-kv: unreachable => sensor -> sink -> protected-kv
Direct grant added sink -> protected-kv
```

The host counts one service call and one write. The [recorder](components/recorder/src/lib.rs) chooses slot 1, but its grant allows **any numeric key**. Decide whether the sink should have that authority.

Try the update against the original approval. This command deliberately exits 1 before any guest starts.

```sh
sunder run update.toml --locked --sample 2000
```

After reviewing the update, select its contract explicitly.

```sh
sunder run update.toml --locked --lockfile update.lock --sample 2000
```

```text
Verified sha256:619c8600de4baa2d690346e60b79af034c01e505b5c04297a1c9a75711829045
Call: sensor -> sink.record-sample
Protected write by sink: authorized
Guest result: 50
Protected map: {1: 50}
```

For your own updates, [create a separate candidate](docs/tutorials/review.md). Use `sunder diff PREVIOUS CANDIDATE --check` in CI to flag any contract change, including a replacement with identical permissions.

## What locked execution verifies

A TOML manifest names component instances, typed bindings, grants and resource limits. A JSON execution contract records the effective policy, execution profile and exact binary digests. SUNDER checks the whole composition against a trusted record, then runs the same prepared components in separate Wasmtime stores. Initialization and delegated calls consume the invocation budget.

**Security scope.** The alpha supports one synchronous scalar service per consumer and an in-memory map that resets on each run. Reachability describes possible influence. A digest establishes identity without proving authorship or safety. Guest limits leave native compilation and overall process memory exposed. [Isolate hostile inputs](docs/guides/deployment.md) before validation, inspection or execution. Avoid production and multi-tenant use.

## Explore and contribute

- [Documentation index](docs/README.md) · [CLI reference](docs/cli.md) · [Security model](docs/security-model.md)
- [Build your own component](docs/tutorials/component.md) · [Embed SUNDER in Rust](docs/guides/embedding.md)
- [Contribute](CONTRIBUTING.md) · [Report a vulnerability privately](SECURITY.md) · [Changelog](CHANGELOG.md)

From the checkout root, `scripts/check.sh` verifies the project and `scripts/release.sh` prepares and tests a Linux archive. Neither publishes a release.

SUNDER uses the [MIT License](LICENSE). See [third-party notices](THIRD_PARTY.md) for dependency terms.
