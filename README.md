# SUNDER

> Explicit authority. Inspectable composition. Enforceable execution.

SUNDER 0.2.0 is an experimental Linux CLI for reviewing untrusted extensions and their dependencies. An extension can influence a protected resource even when its own write is denied. SUNDER explains how that becomes possible, using the same validated composition to select guest providers and authorize actual writes.

```text
plugin ──record-sample──► relay ──record-sample──► storage ──grant──► protected-kv
```

A schema 1 manifest selects local artifacts. This minimal inspection-only composition works beside the manifests in examples/:

```toml
schema-version = 1
name = "single"
[components.recorder]
artifact = "../../target/wasm32-wasip2/release/sunder_storage.wasm"
capabilities = ["protected-kv"]
```

The [multi-hop manifest](examples/multi-hop/sunder.toml) adds an entrypoint, two consumers and two explicit bindings. Instance names identify policy principals, including when several instances use the same file.

## Try it

Use Linux, rustup, a native C linker and registry access or cached build dependencies. Run from the checkout root.

```sh
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-wasip2
scripts/build-guests.sh
rustup run 1.100.1 cargo build --release --locked
target/release/sunder validate examples/multi-hop/sunder.toml
target/release/sunder inspect examples/multi-hop/sunder.toml --component relay
target/release/sunder inspect examples/multi-hop/sunder.toml --format json
target/release/sunder explain examples/multi-hop/sunder.toml plugin protected-kv
target/release/sunder run examples/multi-hop/sunder.toml
rustup run 1.100.1 cargo test --locked
```

Observed multi-hop execution:

```text
Call: plugin -> relay.record-sample
Call: relay -> storage.record-sample
Protected write by plugin: denied
Protected write by storage: authorized
Guest result: 100042
Protected map: {7: 100042}
```

Compare `sunder demo` with `sunder demo --revoke-grant`. Removing the grant leaves the map empty. `sunder demo --remove-binding` fails validation before any guest starts. Inspection compiles components and checks their actual interfaces without instantiating them.

## Scope

The host supports a synchronous scalar WIT service, a mediated numeric key-value operation and acyclic execution. Paths describe potential influence. A service controls which operations it exposes and when it uses a grant. Local files can change between invocations. Comprehensive budgets, production isolation evidence and immutable artifact identity remain open.

v0.1 established execution feasibility. v0.2 adds declarative composition and explanations. v0.3 covers execution contracts, v0.4 hardening and v0.5 public alpha delivery. [Roadmap](docs/roadmap.md) · [Vision](docs/vision.md)

[Manifest](docs/manifest.md) · [CLI](docs/cli.md) · [Authority graph](docs/authority-graph.md) · [Architecture](docs/architecture.md) · [Security model](docs/security-model.md) · [Development](docs/development.md) · [Prior art](docs/prior-art.md) · [Feasibility](docs/feasibility.md)
