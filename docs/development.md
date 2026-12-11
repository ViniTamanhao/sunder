# Local development

Use a Linux host with rustup, a C toolchain/linker, a POSIX shell and network access for initial downloads. Commands below run from the checkout root. Install the exact release and target:

```sh
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-wasip2
```

The root package is the native executable and library. It is the default workspace member. The two cdylib members in components/ each consume a world in wit/demo.wit. The script fixes the guest output directory independently of a caller's Cargo target directory. It builds both in release mode with the committed workspace lockfile.

```sh
scripts/build-guests.sh
cargo build --release --locked
target/release/sunder --version
target/release/sunder --help
target/release/sunder inspect
target/release/sunder inspect --revoke-grant
target/release/sunder inspect --remove-binding
target/release/sunder demo
target/release/sunder demo --revoke-grant
target/release/sunder demo --remove-binding
```

Use the checkout root as the working directory when executing the CLI. The guest paths are relative to it. A custom native Cargo target directory changes the location of the executable. Expected demonstration denials exit successfully. Bad arguments, missing or malformed artifacts, import errors outside the selected scenario, traps and failed observation checks produce a diagnostic and nonzero status.

## Checks

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
rustup run 1.100.1 cargo clippy --release --target wasm32-wasip2 -p sunder-plugin -p sunder-storage --locked -- -D warnings
scripts/build-guests.sh
cargo test --locked
```

src/composition.rs defines the fixed policy, src/broker.rs owns the mutation check and src/runtime.rs links and exercises the guests. tests/execution.rs substitutes invalid and trapping components alongside tests of the normal guest pair. tests/cli.rs checks process status. Rebuild the guest artifacts after editing WIT or guest Rust. Missing fixture files cause a test failure with the build command.

## Troubleshooting

- If rustc cannot find core for wasm32-wasip2, verify that the target is installed for the pinned toolchain. Some tool managers override rust-toolchain.toml; the guest build script invokes the exact toolchain via rustup.
- Build native and guest packages separately. Compiling the entire workspace for one target combines incompatible assumptions about the host and guest runtime.
- An unexpected import after changing a guest is a linking error. Inspect the new dependency or generated bindings before expanding the host interface. These release guests use no_std, scalar WIT types and a guest allocator required by the binding runtime. The host supplies zero WASI interfaces.
- Cranelift compilation can dominate a cold native build. Limit Cargo parallelism on small machines. Cargo dependencies may be cached between clean checkouts. Compiled artifacts live under target/ and are excluded from Git.
