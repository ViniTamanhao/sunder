# Local development

Use Linux, rustup, a native C toolchain/linker and initial access to the Rust distribution and Cargo registry. The workspace pins Rust 1.100.1. Its default member is the native host. Seven independent cdylibs target wasm32-wasip2. Build the host and guests separately.

```sh
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-wasip2
scripts/build-guests.sh
scripts/native-release.sh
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

Run scripts/check.sh with the pinned toolchain installed. This checks seven wasm32-wasip2 guests including the moisture application, the native release, CLI regressions and the release substitution experiment. Run scripts/review-example.sh alone to repeat the latter after a release build. It uses a temporary copy and leaves the source examples alone. For a specific authority-change scenario run the native tests directly.

```sh
rustup run 1.100.1 cargo test --locked --test contracts
rustup run 1.100.1 cargo test --locked verified_execution_retains_exact_compatible_provider
rustup run 1.100.1 cargo test --locked canonical_payload_and_id
```

To inspect a new build, generate a new lock beside examples/multi-hop/sunder.toml, verify it, then run with --locked. The committed documentation lock records the bytes of one measured build. Compiler or checkout differences may change guest output. Use copied byte-identical artifacts when testing relocation. The lifecycle regression uses two fresh directories and checks complete lockfile bytes.

The golden test fixes the compact bytes with no trailing newline and their independently computed prefixed SHA-256 digest. Review any proposed change to that vector as a wire-format change. Keep the original version vector, assign an incompatible format a new version and document the encoding before adding its separate fixtures. [Worked calculation](execution-contracts.md)

For isolated verification export a tracked snapshot into a new directory with no target, change into it, and run the same script with CARGO_TARGET_DIR set to its absolute target path. This exercises local relative manifest paths, actual guest compilation, cold native builds and the public commands. Registry caches and the pinned compiler can be shared.

## Runtime enforcement checks

Install GNU coreutils for timeout and mkfifo and util-linux for prlimit. The standard check runs tests/adversarial.rs including real WAT compilation and supervised child CLIs. No privileged operations are needed. Run the focused suite with `cargo test --locked --test adversarial`. The guest compilation step remains mandatory. Run `scripts/benchmark.sh` with Python 3 for the separate optimized measurements. Only the trusted benchmark can instantiate its fixed core loop without metering.

For a clean rebuild clone locally with `git clone --no-local . /tmp/sunder-clean` into a fresh location, then run scripts/check.sh there with no inherited CARGO_TARGET_DIR. The isolated run can reuse the registry. Keep every canonical vector and run the release substitution workflow on changes to preparation. [Measured results](benchmarks.md)

## Verification record for 0.4.0

The baseline is 2c66f73. The release measurements use 26f431f, before additional negative tests and an error-formatting cap. The final implementation and test tree is b8e8493. Review the full change range. Intermediate commits stage the enforcement features, and 88ee926 captured a partially edited diff call that fails to compile. Its immediate successor 2242747 fixes the call. History was preserved.

Both the working tree and a separate local clone of b8e8493 starting without target/ passed scripts/check.sh. The 45 tests comprised 13 library tests, nine adversarial subprocess tests, three CLI tests, nine contract tests, ten execution tests and one concurrent isolation test. Workspace formatting, native and guest Clippy with warnings denied, four release guest builds, native release and substitution passed. All four guest binaries compared byte-for-byte equal across these builds. The isolated host verified the checked-in format 2 multi-hop record. This is evidence about these builds only.

## Corrective release checks

Use Linux with procfs, GNU timeout, mkfifo and util-linux prlimit. A missing supervisor is a failed check. Run `scripts/check.sh` from a clean checkout. Focused checks after guest compilation include `cargo test --locked --test adversarial` and `cargo test --locked --test isolation`. Preserve all four single-component fixtures and their canonical bytes. Regenerate only separate candidate files when reviewing [profile migration](execution-contracts.md).

The current benchmark script selects Rust 1.100.1 through rustup for Cargo and rustc, clears compiler wrappers and uses the project target directory. Use a clean environment for measurements. Build flags, Cargo configuration, machine load and frequency scaling can still affect timing. [Reproduction and historical results](benchmarks.md)

The 0.4.1 implementation at 9d455e2 passed scripts/check.sh locally and in a separate local clone with an initially absent target directory. Both runs passed 56 tests across 14 library, 19 adversarial, three CLI, nine contract, ten execution and one isolation test. Formatting, native and guest Clippy, guest compilation, native release and compatible substitution passed. All four guest files matched across the two builds. The isolated executable verified the [corrected example](examples/multi-hop-041.lock). Later documentation changes do not alter the tested code.

## Alpha checks

The normal check now includes the independent sensor, preview and recorder crates, all four canonical payloads, CLI sample parsing and help, application integration, [staged example](../scripts/smoke.sh), [controller](../examples/controller.rs) and local Markdown links. Install Python 3. The link check covers relative files and simple heading fragments in the source tree and extracted archive. It skips remote URLs.

Run [release.sh](../scripts/release.sh) for the additional archive extraction, minimal-environment CLI smoke test and offline standalone guest build. Use a clean checkout and default Cargo target directory. Both verification scripts need Linux. The [notice collector](../scripts/notices.py) inventories both Cargo build graphs and includes the pinned Rust library notices. Review [third-party obligations](../THIRD_PARTY.md) whenever inputs change. The separate [review gate](guides/deployment.md) requires rootless Bubblewrap.

The [GitHub Actions workflow](../.github/workflows/check.yml) uses ordinary pull requests, main pushes and manual dispatch. It pins checkout by commit, disables persisted credentials, requests read-only contents, uses a 45-minute job limit and avoids shared build caches and release credentials. Review action pins against the upstream repository when updating. [GitHub Actions security guidance](https://docs.github.com/en/actions/reference/security/secure-use)

### Comparing builds

[scripts/native-release.sh](../scripts/native-release.sh) runs the pinned native release build with source-path remapping. It supplies its own encoded Rust flags for this step. A plain Cargo release build can embed the absolute checkout path in generated Cranelift panic locations. The release workflow maps the checkout and Cargo registry to fixed prefixes, fixes archive entry order, permissions, owners and timestamps, and includes the source revision. Use clean checkouts with the same compiler, dependencies, native linker, platform and default target directory. Compare the emitted SHA-256 files. Do not infer reproducibility across toolchains or publisher identity from equal bytes.
