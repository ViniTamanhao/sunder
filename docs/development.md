# Local development

Use Linux, rustup, a native C toolchain/linker and initial access to the Rust distribution and Cargo registry. The workspace pins Rust 1.100.1. Its default member is the native host. Four independent cdylibs target wasm32-wasip2. Build the host and guests separately.

```sh
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-wasip2
scripts/build-guests.sh
rustup run 1.100.1 cargo build --release --locked
target/release/sunder validate examples/multi-hop/sunder.toml
target/release/sunder run examples/multi-hop/sunder.toml
scripts/check.sh
```

The check script builds the real guest fixtures, checks formatting across the workspace, lints host targets and all release guests on their Wasm target, runs the test suite and builds the native release. It invokes Cargo through the pinned toolchain. No test silently skips missing guests. The build script places guest binaries under target/wasm32-wasip2/release even when the native target directory is overridden. A clean checkout needs installed build tools and dependencies but no prior SUNDER artifacts.

## Changing a boundary

- To add an instance supporting an existing adapter, build its component, add its local artifact under components.ID in a manifest, and explicitly bind every service import. Add the entrypoint only if the composition is executable.
- To change a guest, edit its independent crate under components/ and its world in wit/demo.wit. Keep shared interface identities in sync. Rebuild the guest artifacts before testing.
- To add an adapter, verify the pinned Wasmtime APIs, register the exact interface and shape in validation, supply the typed import and export invocation, and extend provider selection if the new adapter introduces additional outgoing ports. Test incompatible signatures, caller attribution and traps with real components. Revisit topology ordering if consumers can have multiple service ports.
- To add a host capability, document its precise operations and resource scope, extend the schema whitelist and duplicate checks, and implement deny-by-default checks using the actual store identity. Test denied mutation, revocation, explanation and independent instances. Graph analysis alone cannot authorize anything.
- Keep the graph independently testable using labelled edges and direct grants. Changes to witness ordering affect inspection output. Update examples and documentation alongside observable behavior.

## Troubleshooting

Missing fixture errors include the artifact path and build command. Resolve relative paths against the manifest's directory. Use explicit rustup run commands if an environment variable overrides the pinned toolchain. An unexpected import is a validation failure. Inspect the guest's generated world and dependencies before extending the host. The release guests use no_std, scalar WIT values and a guest allocator. Cold compilation of Cranelift takes time and memory. Limiting Cargo parallelism can help on small machines.

[Verification script](../scripts/check.sh) · [CLI examples](cli.md) · [Architecture](architecture.md)

## Reproduce the contract experiments

Run scripts/check.sh with the pinned toolchain installed. This checks all four wasm32-wasip2 guests including storage-alt, the native release, CLI regressions and the release substitution experiment. Run scripts/review-example.sh alone to repeat the latter after a release build. It uses a temporary copy and leaves the source examples alone. For a specific authority-change scenario run the native tests directly.

```sh
rustup run 1.100.1 cargo test --locked --test contracts
rustup run 1.100.1 cargo test --locked verified_execution_retains_exact_compatible_provider
rustup run 1.100.1 cargo test --locked canonical_payload_and_id
```

To inspect a new build, generate a new lock beside examples/multi-hop/sunder.toml, verify it, then run with --locked. The committed documentation lock records the bytes of one measured build. Compiler or checkout differences may change guest output. Use copied byte-identical artifacts when testing relocation. The lifecycle regression uses two fresh directories and checks complete lockfile bytes.

The golden test fixes the compact bytes with no trailing newline and their independently computed prefixed SHA-256 digest. Review any proposed change to that vector as a wire-format change. Keep the original version vector, assign an incompatible format a new version and document the encoding before adding its separate fixtures. [Worked calculation](execution-contracts.md)

For isolated verification export a tracked snapshot into a new directory with no target, change into it, and run the same script with CARGO_TARGET_DIR set to its absolute target path. This exercises local relative manifest paths, actual guest compilation, cold native builds and the public commands. Registry caches and the pinned compiler can be shared.

## Runtime enforcement checks

Install GNU coreutils for timeout and mkfifo. The standard check runs tests/adversarial.rs including real WAT compilation and supervised child CLIs. No privileged operations are needed. Run the focused suite with `cargo test --locked --test adversarial`. The guest compilation step remains mandatory. Run `scripts/benchmark.sh` with Python 3 for the separate optimized measurements. Only the trusted benchmark can instantiate its fixed core loop without metering.

For a clean rebuild clone locally with `git clone --no-local . /tmp/sunder-clean` into a fresh location, then run scripts/check.sh there with no inherited CARGO_TARGET_DIR. The isolated run can reuse the registry. Keep both canonical vectors and run the release substitution workflow on changes to preparation. [Measured results](benchmarks.md)
