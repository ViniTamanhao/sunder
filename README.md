# SUNDER

> Explicit authority. Inspectable composition. Enforceable execution.

SUNDER is an experimental Linux CLI for examining how a component binding changes the authority of an extension. A plugin with no storage grant can still influence a protected host resource by calling a service. Version 0.1.0 lets you inspect that route, exercise it and remove either edge to observe the effect.

```text
plugin ── record-sample(u16) ──► storage ── granted put ──► host KV
   └────────────── direct put ───────────── denied by broker
```

## Run the experiment

Use Linux with rustup, a native C linker and access to the Rust distribution and Cargo registry on the first build. From the repository root:

```sh
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-wasip2
scripts/build-guests.sh
cargo build --release --locked
target/release/sunder inspect
target/release/sunder demo
```

The default demo prints:

```text
Initialized storage and plugin in separate stores.
Direct plugin write denied. Protected map unchanged.
plugin -> storage.record-sample(42) -> protected-kv: authorized
Storage receipt: 100042. Protected map: {7: 100042}
```

Compare a denied operation with a missing import:

```sh
target/release/sunder demo --revoke-grant
target/release/sunder demo --remove-binding
cargo test --locked
```

Both flags also work with `inspect`. Inspection reads the built-in policy and requires no guest artifacts. The demo verifies the broker's observations before reporting success. Each run starts with an empty map.

## Status and direction

The implemented experiment has two Rust guests, a single WIT service binding and one host capability. The artifacts are local files chosen by the operator. Production isolation, resource budgets, behavioral analysis and artifact identity verification remain open. The proposed distinction is the ability to review authority changes across a composition. The current example establishes feasibility for a single route.

v0.2 will explore declarative composition and authority analysis, v0.3 execution contracts, v0.4 hardening and v0.5 a public alpha. [Roadmap](docs/roadmap.md) · [Vision](docs/vision.md)

Read the [architecture](docs/architecture.md), [security model](docs/security-model.md) and [development workflow](docs/development.md) for implementation details. The [prior-art comparison](docs/prior-art.md) and [feasibility assessment](docs/feasibility.md) explain the case for further work.
