# Local development

Use Linux, rustup, a native C toolchain/linker and initial access to the Rust distribution and Cargo registry. The workspace pins Rust 1.100.1. Its default member is the native host. Three independent cdylibs target wasm32-wasip2. Build the host and guests separately.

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
